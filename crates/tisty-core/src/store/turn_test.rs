use super::*;
use std::collections::HashSet;
use std::time::{Duration, Instant};

fn task() -> (ulid::Ulid, Op) {
    let id = ulid::Ulid::generate();
    let op = Op::TaskAdd {
        id,
        d: crate::event::TaskAdd::new("turn", "a0"),
    };
    (id, op)
}

fn ids_read(root: &Path) -> Vec<ulid::Ulid> {
    read_all(root)
        .unwrap()
        .into_iter()
        .filter_map(|one| match one.op {
            Op::TaskAdd { id, .. } => Some(id),
            _ => None,
        })
        .collect()
}

fn the_turn(dir: &Path) -> File {
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(TURN))
        .unwrap()
}

#[test]
fn the_turn_is_kept_for_one_hold_and_let_go_after_it() {
    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();

    store.append(task().1).unwrap();
    assert!(store.turn.is_none());
    assert!(store.lock.is_none());

    store
        .locked(|inside| {
            assert!(inside.turn.is_some());
            assert!(inside.lock.is_some());
            Ok(())
        })
        .unwrap();
    assert!(store.turn.is_none());
    assert!(store.lock.is_none());
}

#[test]
fn nobody_queued_behind_when_there_is_no_handle_on_the_turn() {
    assert!(!queued_behind(None));
}

#[test]
fn a_writer_alone_on_the_turn_is_never_queued_behind_however_often_it_asks() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    std::fs::create_dir_all(&dir).unwrap();
    let held = in_turn(&dir).unwrap().unwrap();
    assert!(held.turn.is_some());

    for _ in 0..500 {
        assert!(!queued_behind(held.turn.as_ref()));
    }
}

#[test]
fn a_writer_with_another_one_waiting_on_the_turn_is_queued_behind() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    std::fs::create_dir_all(&dir).unwrap();
    let held = in_turn(&dir).unwrap().unwrap();
    let waiting = the_turn(&dir);
    waiting.try_lock().unwrap();

    assert!(queued_behind(held.turn.as_ref()));

    waiting.unlock().unwrap();
    assert!(!queued_behind(held.turn.as_ref()));
}

#[test]
fn a_hand_that_lets_go_and_comes_straight_back_goes_behind_the_one_waiting() {
    let tmp = tempfile::tempdir().unwrap();
    let mut back = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    let mut waiter = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    let (mut behind, mut expected) = (0, 0);

    for _ in 0..20 {
        let (waited, returned) = std::thread::scope(|scope| {
            let waiting = back
                .locked(|inside| {
                    let waiting = scope.spawn(|| {
                        let (id, op) = task();
                        waiter.append(op).ok().map(|_| id)
                    });
                    while !queued_behind(inside.turn.as_ref()) && !waiting.is_finished() {
                        std::thread::yield_now();
                    }
                    Ok(waiting)
                })
                .unwrap();
            let (id, op) = task();
            let returned = back.append(op).ok().map(|_| id);
            (waiting.join().unwrap(), returned)
        });
        // A disk that stalls past the deadline turns one away; there is no order to hold then.
        let (Some(waited), Some(returned)) = (waited, returned) else {
            continue;
        };
        let read = ids_read(tmp.path());
        expected += 1;
        let at = |id| read.iter().position(|one| *one == id).unwrap();
        behind += usize::from(at(waited) < at(returned));
    }

    assert!(
        expected >= 10,
        "the one waiting took its turn in {expected} of 20"
    );
    assert_eq!(behind, expected, "a hand cut in on the one waiting");
}

#[test]
fn a_crowded_hand_holds_back_before_it_asks_again() {
    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();

    let let_go = Instant::now();
    store.crowded = Some(let_go);
    store.append(task().1).unwrap();

    assert!(let_go.elapsed() >= LOCK_COURTESY);
    const { assert!(LOCK_COURTESY.as_micros() >= LOCK_POLL.as_micros() * 4) };
    assert!(store.crowded.is_none());
}

#[test]
fn a_turn_that_cannot_be_opened_leaves_the_lock_alone_to_decide_and_nobody_crowded() {
    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    std::fs::create_dir(tmp.path().join("dev_a").join(TURN)).unwrap();
    let mut written = Vec::new();

    for _ in 0..20 {
        let (id, op) = task();
        store.append(op).unwrap();
        written.push(id);
        assert!(store.crowded.is_none());
        assert!(store.turn.is_none());
    }

    assert_eq!(ids_read(tmp.path()), written);
}

#[test]
fn alone_keeps_a_store_out_until_it_is_dropped() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    let guard = alone(&dir).unwrap();

    let started = Instant::now();
    let refused = store.append(task().1);
    let waited = started.elapsed();
    assert!(matches!(refused, Err(Error::AlreadyRunning)));
    assert!(waited >= Duration::from_millis(400), "{waited:?}");
    assert!(waited < Duration::from_secs(3), "{waited:?}");

    drop(guard);
    store.append(task().1).unwrap();
    assert_eq!(ids_read(tmp.path()).len(), 1);
}

const EACH: usize = 150;

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Hand {
    wrote: Vec<ulid::Ulid>,
    refused: usize,
    broke: Vec<String>,
}

impl Hand {
    fn append(&mut self, store: &mut Store) {
        let (id, op) = task();
        match store.append(op) {
            Ok(_) => self.wrote.push(id),
            Err(Error::AlreadyRunning) => self.refused += 1,
            Err(why) => self.broke.push(format!("{why:?}")),
        }
    }
}

fn appended(root: &Path, many: usize) -> Hand {
    let mut store = Store::open(root, DeviceId("dev_a".into())).unwrap();
    let mut hand = Hand::default();
    for _ in 0..many {
        hand.append(&mut store);
    }
    hand
}

// `read_all` drops a repeated line, so a doubled event shows only in the segments themselves.
fn ids_on_disk(root: &Path) -> Vec<ulid::Ulid> {
    let mut events = Vec::new();
    for segment in segments_in(&root.join("dev_a")).unwrap() {
        read_segment(&segment, &mut events).unwrap();
    }
    let added = events.into_iter().filter_map(|one| match one.op {
        Op::TaskAdd { id, .. } => Some(id),
        _ => None,
    });
    added.collect()
}

// Looked at before any refusal, so a slow disk never hides a lost or a doubled event.
fn none_lost_nor_doubled(root: &Path, hands: &[&Hand]) {
    let written = ids_on_disk(root);
    let read = ids_read(root);
    let kept: HashSet<_> = read.iter().collect();
    let told: HashSet<_> = hands.iter().flat_map(|hand| &hand.wrote).collect();
    let lost: Vec<_> = told.difference(&kept).collect();
    let unasked: Vec<_> = kept.difference(&told).collect();
    let broke: Vec<_> = hands.iter().flat_map(|hand| &hand.broke).collect();

    assert!(lost.is_empty(), "written and lost: {lost:?}, {broke:?}");
    assert_eq!(kept.len(), written.len(), "an event was doubled, {broke:?}");
    assert!(
        unasked.is_empty(),
        "kept though its write failed: {unasked:?}, {broke:?}"
    );
    assert!(broke.is_empty(), "a write failed: {broke:?}");
}

#[test]
fn turn_child_process() {
    let (Ok(dir), Ok(who)) = (
        std::env::var("TISTY_TURN_CHILD_DIR"),
        std::env::var("TISTY_TURN_CHILD_WHO"),
    ) else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let hand = serde_json::to_vec(&appended(&dir, EACH)).unwrap();
    std::fs::write(dir.join(format!("child_{who}.json")), hand).unwrap();
}

#[test]
fn two_other_processes_and_this_one_writing_with_no_pause_lose_and_double_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let exe = std::env::current_exe().unwrap();
    let mut children: Vec<_> = ["one", "two"]
        .iter()
        .map(|who| {
            std::process::Command::new(&exe)
                .args(["turn_child_process", "--nocapture", "--test-threads=1"])
                .env("TISTY_TURN_CHILD_DIR", tmp.path())
                .env("TISTY_TURN_CHILD_WHO", who)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();

    let mut hands = vec![appended(tmp.path(), EACH)];
    for child in &mut children {
        assert!(child.wait().unwrap().success(), "a child ran to the end");
    }
    for who in ["one", "two"] {
        let said = std::fs::read(tmp.path().join(format!("child_{who}.json"))).unwrap();
        hands.push(serde_json::from_slice(&said).unwrap());
    }

    none_lost_nor_doubled(tmp.path(), &hands.iter().collect::<Vec<_>>());
    assert!(ends_whole(&tmp.path().join("dev_a").join(ACTIVE)));
    // A disk that stalls past the deadline turns writes away, but no hand is left without its share.
    for hand in &hands {
        assert_eq!(hand.wrote.len() + hand.refused, EACH);
        assert!(
            hand.wrote.len() * 2 >= EACH,
            "a hand was turned away {} times of {EACH}",
            hand.refused
        );
    }
}

#[test]
fn opening_stores_nonstop_never_turns_a_writer_away() {
    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let mut hand = Hand::default();

    std::thread::scope(|scope| {
        let opening = scope.spawn(|| {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
            }
        });
        for _ in 0..300 {
            hand.append(&mut store);
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        opening.join().unwrap();
    });

    none_lost_nor_doubled(tmp.path(), &[&hand]);
    assert_eq!(ids_read(tmp.path()), hand.wrote);
    assert!(hand.refused <= 2, "{} writes turned away", hand.refused);
}

#[test]
fn a_catch_up_that_fails_lets_go_of_the_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("dev_a");
    let mut store = Store::open(tmp.path(), DeviceId("dev_a".into())).unwrap();
    store.append(task().1).unwrap();
    std::fs::remove_file(dir.join(ACTIVE)).unwrap();
    std::fs::create_dir(dir.join(ACTIVE)).unwrap();

    assert!(store.append(task().1).is_err());

    assert!(store.lock.is_none());
    assert!(store.turn.is_none());
    let started = Instant::now();
    assert!(alone(&dir).is_some());
    assert!(started.elapsed() < Duration::from_millis(400));
}
