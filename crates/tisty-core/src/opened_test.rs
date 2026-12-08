use super::*;
use crate::event::{DeviceId, DocAdd, FolderAdd, ListAdd, TaskAdd};
use crate::{Op, Store};
use ulid::Ulid;

const CANARY: &str = "CANARIO-7f3a";

struct Opened {
    _tmp: tempfile::TempDir,
    store_root: std::path::PathBuf,
    cache_dir: std::path::PathBuf,
    diary: std::path::PathBuf,
    state: State,
}

fn opened_with_canaries() -> Opened {
    let tmp = tempfile::tempdir().unwrap();
    let store_root = tmp.path().join("store");
    let cache_dir = tmp.path().join("cache");
    let mut store = Store::open(&store_root, DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskAdd {
            id: Ulid::generate(),
            d: TaskAdd::new(format!("{CANARY} task title"), "a0"),
        })
        .unwrap();
    store
        .append(Op::ListAdd {
            id: Ulid::generate(),
            d: ListAdd {
                name: format!("{CANARY} list"),
                order: "a0".into(),
                color: None,
            },
        })
        .unwrap();
    let shelf = Ulid::generate();
    store
        .append(Op::FolderAdd {
            id: shelf,
            d: FolderAdd {
                name: format!("{CANARY} folder"),
                order: "a0".into(),
                parent: None,
                icon: None,
                color: None,
                computer: None,
            },
        })
        .unwrap();
    store
        .append(Op::DocAdd {
            id: Ulid::generate(),
            d: DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: format!("{CANARY}-doc.md"),
                order: "a0".into(),
                folder: Some(shelf),
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    let (state, _) = crate::cache::project_telling(&store_root, &cache_dir).unwrap();
    let diary = tmp.path().join("diary").join("tisty.log");
    Opened {
        _tmp: tmp,
        store_root,
        cache_dir,
        diary,
        state,
    }
}

fn said_by(opened: &Opened, read: Read, took: Duration) -> String {
    witness::keeps(opened.diary.clone(), true);
    told(
        &opened.store_root,
        &opened.cache_dir,
        &opened.state,
        read,
        took,
    );
    witness::stops();
    std::fs::read_to_string(&opened.diary).unwrap_or_default()
}

#[test]
fn coarse_keeps_one_significant_figure() {
    assert_eq!(coarse(Duration::from_millis(7)), 0);
    assert_eq!(coarse(Duration::from_millis(37)), 30);
    assert_eq!(coarse(Duration::from_millis(412)), 400);
    assert_eq!(coarse(Duration::from_millis(1_890)), 1_000);
}

#[test]
fn reading_the_store_is_told_once_with_counts_and_the_cache_code() {
    let _alone = witness::ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let opened = opened_with_canaries();

    let diary = said_by(&opened, Read::CaughtUp, Duration::from_millis(412));

    let lines: Vec<&str> = diary
        .lines()
        .filter(|line| line.contains("the store was read"))
        .collect();
    assert_eq!(lines.len(), 1, "{diary}");
    let line = lines[0];
    assert!(line.contains(" NOTE "), "{line}");
    assert!(line.contains("cache=caught-up"), "{line}");
    assert!(line.contains("tasks=1"), "{line}");
    assert!(line.contains("lists=1"), "{line}");
    assert!(line.contains("docs=1"), "{line}");
    assert!(line.contains("attachments=0"), "{line}");
    assert!(line.contains("machines="), "{line}");
    assert!(line.contains("store_bytes="), "{line}");
    assert!(line.contains("cache_bytes="), "{line}");
    assert!(line.contains("ms=400"), "{line}");
    assert!(line.contains(&format!("schema={SCHEMA_VERSION}")), "{line}");
}

#[test]
fn what_the_person_wrote_never_reaches_the_log_of_a_read() {
    let _alone = witness::ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let opened = opened_with_canaries();

    let diary = said_by(&opened, Read::Fresh, Duration::from_millis(5));

    assert!(diary.contains("the store was read"), "{diary}");
    assert!(!diary.contains("CANARIO"), "{diary}");
}

#[test]
fn a_store_that_weighs_something_says_so() {
    let _alone = witness::ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let opened = opened_with_canaries();

    assert!(history_weighs(&opened.store_root) > 0);
    assert!(cache_weighs(&opened.cache_dir) > 0);
    assert_eq!(history_weighs(&opened.store_root.join("missing")), 0);
    assert_eq!(cache_weighs(&opened.cache_dir.join("missing")), 0);
}

#[test]
fn a_quick_replay_writes_nothing_and_a_slow_one_writes_one_note() {
    let _alone = witness::ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("tisty.log");
    witness::keeps(at.clone(), true);

    replayed(Read::Rebuilt, 10, SLOW_REPLAY - Duration::from_millis(1));
    let quick = std::fs::read_to_string(&at).unwrap_or_default();
    replayed(Read::Uncached, 120_000, Duration::from_millis(2_345));
    witness::stops();
    let slow = std::fs::read_to_string(&at).unwrap_or_default();

    assert!(!quick.contains("slowly"), "{quick}");
    let line = slow
        .lines()
        .find(|line| line.contains("the whole history was read again, slowly"))
        .unwrap_or_else(|| panic!("{slow}"));
    assert!(line.contains("cache=none"), "{line}");
    assert!(line.contains("events=120000"), "{line}");
    assert!(line.contains("ms=2000"), "{line}");
}
