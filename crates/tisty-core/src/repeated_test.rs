use super::*;
use crate::event::{DeviceKind, LogAdd, StepAdd, TaskAdd};

const PAGE: &str = "https://github.com/ana/calendar/pull/7";

struct Room {
    _tmp: tempfile::TempDir,
    paths: Paths,
}

fn id(said: &str) -> DeviceId {
    DeviceId(said.into())
}

fn room() -> Room {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let room = Room { _tmp: tmp, paths };
    for agent in ["dev_mine", "dev_theirs"] {
        room.write(
            agent,
            None,
            vec![Op::DeviceJoin {
                d: id(agent),
                k: Some(DeviceKind::Agent),
                p: None,
            }],
        );
    }
    room
}

impl Room {
    fn write(&self, who: &str, via: Option<&str>, ops: Vec<Op>) {
        Store::open(self.paths.store(), id(who))
            .unwrap()
            .speaking_through(via.map(crate::agent::through_plugin))
            .write_batch(ops)
            .unwrap();
    }

    fn made(&self, who: &str, plugin: &str, page: &str) -> TaskId {
        self.made_with(who, plugin, page, |_| {}, &["Read it"])
    }

    fn made_with(
        &self,
        who: &str,
        plugin: &str,
        page: &str,
        says: fn(&mut TaskAdd),
        steps: &[&str],
    ) -> TaskId {
        let id = ulid::Ulid::generate();
        let mut d = TaskAdd::new("Review the change", "a0");
        d.source = Some(page.to_owned());
        d.for_person = true;
        says(&mut d);
        let mut ops = vec![Op::TaskAdd { id, d }];
        ops.extend(steps.iter().map(|text| Op::StepAdd {
            id,
            d: StepAdd {
                step: ulid::Ulid::generate(),
                text: (*text).into(),
                order: "a0".into(),
            },
        }));
        self.write(who, Some(plugin), ops);
        id
    }

    fn state(&self) -> State {
        State::replay(&crate::store::read_all(self.paths.store()).unwrap())
    }

    fn let_go(&self, task: TaskId) -> Vec<TaskId> {
        let_go(&self.paths, &id("dev_person"), &id("dev_mine"), &[task]).unwrap()
    }
}

#[test]
fn a_repeat_nobody_touched_goes_and_the_other_still_answers_for_its_page() {
    let room = room();
    let theirs = room.made("dev_theirs", "board", PAGE);
    let mine = room.made("dev_mine", "board", PAGE);

    assert_eq!(room.let_go(mine), [mine]);

    let state = room.state();
    assert!(!state.tasks.contains_key(&mine));
    assert_eq!(sourced::already(&state, PAGE), Some(theirs));

    room.write("dev_person", None, vec![Op::TaskDelete { id: theirs }]);
    let state = room.state();
    let answers = sourced::already(&state, PAGE).unwrap();
    assert!(!state.tasks.contains_key(&answers));
}

#[test]
fn one_that_anybody_touched_or_that_anything_names_stays() {
    let note = |id| Op::TaskLog {
        id,
        d: LogAdd::new(ulid::Ulid::generate(), "Mine"),
    };
    type Touch = Box<dyn Fn(&Room, TaskId)>;
    let touches: [(&str, Touch); 6] = [
        (
            "a note of the person",
            Box::new(move |room, task| room.write("dev_person", None, vec![note(task)])),
        ),
        (
            "a note of the same plugin",
            Box::new(move |room, task| room.write("dev_mine", Some("board"), vec![note(task)])),
        ),
        (
            "a task that hangs from it",
            Box::new(|room, task| {
                let mut d = TaskAdd::new("A part", "a1");
                d.part_of = Some(task);
                let id = ulid::Ulid::generate();
                room.write("dev_person", None, vec![Op::TaskAdd { id, d }]);
            }),
        ),
        (
            "a link in another task",
            Box::new(|room, task| {
                let link = format!("See tisty://task/{}", task.to_string().to_ascii_lowercase());
                let d = TaskAdd::new(link, "a1");
                let id = ulid::Ulid::generate();
                room.write("dev_person", None, vec![Op::TaskAdd { id, d }]);
            }),
        ),
        (
            "a link in a document",
            Box::new(|room, task| {
                std::fs::create_dir_all(room.paths.docs()).unwrap();
                let at = room.paths.docs().join("dev_a-0001.md");
                std::fs::write(at, format!("# Notes\n\n[It](tisty://task/{task})\n")).unwrap();
            }),
        ),
        (
            "it is done",
            Box::new(|room, id| {
                room.write("dev_person", None, vec![Op::TaskDone { id, filled: false }]);
            }),
        ),
    ];
    for (what, touch) in touches {
        let room = room();
        room.made("dev_theirs", "board", PAGE);
        let mine = room.made("dev_mine", "board", PAGE);
        touch(&room, mine);

        assert_eq!(room.let_go(mine), [], "{what}");
        assert!(room.state().tasks.contains_key(&mine), "{what}");
    }
}

#[test]
fn one_that_says_more_than_the_other_stays_and_one_that_says_less_goes() {
    type Says = fn(&mut TaskAdd);
    let more: [(&str, Says, &[&str]); 4] = [
        ("a step", |_| {}, &["Read it", "Answer"]),
        (
            "a deadline",
            |d| {
                d.deadline = Some(crate::model::DateSpec::all_day(
                    jiff::civil::date(2026, 12, 30),
                    "UTC",
                ))
            },
            &["Read it"],
        ),
        (
            "a list",
            |d| d.list = Some(ulid::Ulid::generate()),
            &["Read it"],
        ),
        ("a title", |d| d.title = "Ana's change".into(), &["Read it"]),
    ];
    for (what, says, steps) in more {
        let room = room();
        room.made("dev_theirs", "board", PAGE);
        let mine = room.made_with("dev_mine", "board", PAGE, says, steps);
        assert_eq!(room.let_go(mine), [], "{what}");
    }
    let room = room();
    room.made("dev_theirs", "board", PAGE);
    let mine = room.made_with("dev_mine", "board", PAGE, |_| {}, &[]);
    assert_eq!(room.let_go(mine), [mine]);
}

#[test]
fn while_the_agent_is_writing_both_stay() {
    let room = room();
    room.made("dev_theirs", "board", PAGE);
    let mine = room.made("dev_mine", "board", PAGE);
    let writing = crate::store::alone(&room.paths.store().join("dev_mine")).unwrap();
    assert_eq!(room.let_go(mine), []);
    drop(writing);
    assert_eq!(room.let_go(mine), [mine]);
}

#[test]
fn it_goes_only_for_the_same_page_of_the_same_plugin_standing_from_another_computer() {
    for (who, plugin, page) in [
        ("dev_theirs", "other", PAGE),
        (
            "dev_theirs",
            "board",
            "https://github.com/ana/calendar/pull/8",
        ),
        ("dev_mine", "board", PAGE),
    ] {
        let room = room();
        room.made(who, plugin, page);
        let mine = room.made("dev_mine", "board", PAGE);
        assert_eq!(room.let_go(mine), [], "{who} {plugin} {page}");
    }
    for ended in [|id| Op::TaskDrop { id }, |id| Op::TaskDelete { id }] {
        let room = room();
        let theirs = room.made("dev_theirs", "board", PAGE);
        let mine = room.made("dev_mine", "board", PAGE);
        room.write("dev_person", None, vec![ended(theirs)]);
        assert_eq!(room.let_go(mine), []);
    }
}

#[test]
fn one_made_by_another_computer_or_by_another_plugin_is_not_ours_to_let_go() {
    let room = room();
    let theirs = room.made("dev_theirs", "board", PAGE);
    room.made("dev_mine", "board", PAGE);
    assert_eq!(room.let_go(theirs), []);
}

#[test]
fn it_is_known_not_to_have_left_only_by_what_is_kept_here_and_by_the_place() {
    let room = room();
    room.made("dev_theirs", "board", PAGE);
    let aside = room.paths.docs().join("..").join("aside");
    let mine = |state: &State, there: bool| {
        never_left(state, Some(&aside), |by, _| *by != id("dev_mine") || there)
    };

    let first = room.made("dev_mine", "board", PAGE);
    assert_eq!(mine(&room.state(), false), [], "nothing is kept yet");

    drop(Offering::begins(Some(&aside)));
    assert_eq!(mine(&room.state(), false), [], "{first} may have left");

    room.write("dev_person", None, vec![Op::TaskDelete { id: first }]);
    std::thread::sleep(std::time::Duration::from_millis(5));
    let later = room.made("dev_mine", "board", PAGE);
    assert_eq!(mine(&room.state(), false), [later]);
    assert_eq!(mine(&room.state(), true), [], "the place holds it");
    assert_eq!(never_left(&room.state(), None, |_, _| false), []);

    std::fs::write(aside.join(OFFERED), "not a time").unwrap();
    assert_eq!(mine(&room.state(), false), []);
}

#[test]
fn a_clock_set_back_never_makes_what_left_look_new() {
    let tmp = tempfile::tempdir().unwrap();
    let ahead = now() + 60_000;
    std::fs::write(tmp.path().join(OFFERED), ahead.to_string()).unwrap();
    drop(Offering::begins(Some(tmp.path())));
    assert_eq!(offered(tmp.path()), Some(ahead));
}

struct Rounds {
    room: Room,
    aside: std::path::PathBuf,
}

impl Rounds {
    fn new() -> Self {
        let room = room();
        let aside = room.paths.docs().join("..").join("aside");
        Self { room, aside }
    }

    fn flushes(&self, before: impl FnOnce(&Room), during: impl FnOnce(&Room)) -> u64 {
        let store = self.room.paths.store().to_path_buf();
        let seen = crate::cache::fingerprint(&store);
        let told = self.room.state();
        before(&self.room);
        let _ = crate::counting::flushes_from_now();
        let round = Offering::of_a_round(Some(&self.aside), &store, seen, &told);
        let begun = crate::counting::flushes_from_now();
        during(&self.room);
        let _ = crate::counting::flushes_from_now();
        drop(round);
        begun + crate::counting::flushes_from_now()
    }

    fn quiet(&self) -> u64 {
        self.flushes(|_| {}, |_| {})
    }

    fn until(&self) -> Option<u64> {
        offered(&self.aside)
    }
}

#[test]
fn a_round_writes_only_for_a_task_of_a_plugin_that_what_is_kept_would_leave_out() {
    let rounds = Rounds::new();
    assert_eq!(rounds.quiet(), 1, "nothing was kept yet");
    let first = rounds.until();
    assert_eq!(rounds.quiet(), 0);

    let plain = ulid::Ulid::generate();
    let add = |id| Op::TaskAdd {
        id,
        d: TaskAdd::new("Buy bread", "a0"),
    };
    rounds.room.write("dev_person", None, vec![add(plain)]);
    assert_eq!(rounds.quiet(), 0, "no plugin made it");
    assert_eq!(rounds.until(), first);

    std::thread::sleep(std::time::Duration::from_millis(5));
    let mine = rounds.room.made("dev_mine", "board", PAGE);
    assert_eq!(rounds.quiet(), 1);
    assert!(rounds.until() >= Some(mine.timestamp_ms()));
    assert_eq!(rounds.quiet(), 0, "it counts already");
}

#[test]
fn a_task_written_while_a_round_runs_counts_as_gone_out() {
    let rounds = Rounds::new();
    rounds.quiet();
    let makes = |room: &Room| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        room.made("dev_mine", "board", PAGE);
    };
    for (what, flushes) in [
        (
            "after what is there was read",
            rounds.flushes(makes, |_| {}),
        ),
        ("while it sends", rounds.flushes(|_| {}, makes)),
    ] {
        assert_eq!(flushes, 1, "{what}");
        let newest = newest_of_a_plugin(&rounds.room.state());
        assert!(rounds.until() >= Some(newest), "{what}");
    }
}

#[test]
fn a_task_dated_ahead_counts_once_it_goes_out_and_is_not_written_again_each_round() {
    let rounds = Rounds::new();
    rounds.quiet();
    let ahead = ulid::Ulid::from_parts(now() + 3_600_000, 7);
    let mut d = TaskAdd::new("Review the change", "a0");
    d.source = Some(PAGE.into());
    let add = vec![Op::TaskAdd { id: ahead, d }];
    rounds.room.write("dev_mine", Some("board"), add);

    assert_eq!(rounds.quiet(), 1);
    assert_eq!(rounds.until(), Some(ahead.timestamp_ms()));
    assert_eq!(rounds.quiet(), 0);
}

#[test]
fn a_store_that_could_not_be_looked_at_counts_as_changed() {
    let rounds = Rounds::new();
    rounds.quiet();
    let store = rounds.room.paths.store().to_path_buf();
    let _ = crate::counting::flushes_from_now();
    let told = rounds.room.state();
    drop(Offering::of_a_round(
        Some(&rounds.aside),
        &store,
        String::new(),
        &told,
    ));
    assert_eq!(crate::counting::flushes_from_now(), 1);
}
