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
    store: std::path::PathBuf,
}

impl Rounds {
    fn new() -> Self {
        let room = room();
        let aside = room.paths.docs().join("..").join("aside");
        for (agent, host) in [("dev_mine", "dev_person"), ("dev_theirs", "dev_other")] {
            let host = vec![Op::DeviceHost {
                d: id(agent),
                of: id(host),
                p: None,
            }];
            room.write(agent, None, host);
        }
        let store = room.paths.store().to_path_buf();
        Self { room, aside, store }
    }

    fn round(&self, state: &State) -> Offering<'_> {
        Offering::of_a_round(Some(&self.aside), &self.store, "dev_person", state)
    }

    fn flushes(&self, during: impl FnOnce(&Room)) -> u64 {
        let state = self.room.state();
        let _ = crate::counting::flushes_from_now();
        let round = self.round(&state);
        let begun = crate::counting::flushes_from_now();
        during(&self.room);
        let _ = crate::counting::flushes_from_now();
        drop(round);
        begun + crate::counting::flushes_from_now()
    }

    fn quiet(&self) -> u64 {
        self.flushes(|_| {})
    }

    fn makes(&self) -> TaskId {
        std::thread::sleep(std::time::Duration::from_millis(5));
        self.room.made("dev_mine", "board", PAGE)
    }

    fn covers(&self, task: TaskId) -> bool {
        offered(&self.aside) >= Some(task.timestamp_ms())
    }
}

fn plain(title: &str) -> Vec<Op> {
    let id = ulid::Ulid::generate();
    let d = TaskAdd::new(title, "a0");
    vec![Op::TaskAdd { id, d }]
}

#[test]
fn a_round_writes_only_for_a_task_of_a_plugin_that_what_is_kept_would_leave_out() {
    let rounds = Rounds::new();
    assert_eq!(rounds.quiet(), 1, "nothing was kept yet");
    let first = offered(&rounds.aside);
    assert_eq!(rounds.quiet(), 0);

    std::thread::sleep(std::time::Duration::from_millis(5));
    rounds.room.write("dev_person", None, plain("Buy bread"));
    rounds.room.write("dev_mine", None, plain("Read the mail"));
    assert_eq!(rounds.quiet(), 0, "no plugin made one");
    assert_eq!(offered(&rounds.aside), first);

    let mine = rounds.makes();
    rounds.room.write("dev_mine", None, plain("Call back"));
    assert_eq!(rounds.quiet(), 1);
    assert!(rounds.covers(mine));
    assert_eq!(rounds.quiet(), 0, "it counts already");
}

#[test]
fn a_task_the_state_read_before_does_not_hold_counts_as_it_begins() {
    let rounds = Rounds::new();
    rounds.quiet();
    let read_before = rounds.room.state();
    let mine = rounds.makes();
    let round = rounds.round(&read_before);
    assert!(rounds.covers(mine), "it is said before anything leaves");
    drop(round);
}

#[test]
fn a_task_written_while_a_round_runs_counts_as_gone_out() {
    let rounds = Rounds::new();
    rounds.quiet();
    let state = rounds.room.state();
    let round = rounds.round(&state);
    let mine = rounds.makes();
    assert!(!rounds.covers(mine));
    drop(round);
    assert!(rounds.covers(mine));
}

#[test]
fn a_task_dated_ahead_counts_once_it_goes_out_and_is_not_written_again_each_round() {
    let rounds = Rounds::new();
    rounds.quiet();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let ahead = ulid::Ulid::from_parts(now() + 3_600_000, 7);
    let d = TaskAdd::new("Review the change", "a0");
    let add = vec![Op::TaskAdd { id: ahead, d }];
    rounds.room.write("dev_mine", Some("board"), add);

    assert_eq!(rounds.quiet(), 1);
    assert!(rounds.covers(ahead));
    assert_eq!(rounds.quiet(), 0);
}

#[test]
fn an_assistant_the_log_calls_anothers_still_answers_for_what_it_makes_here() {
    let rounds = Rounds::new();
    rounds.quiet();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let taken_up = rounds.room.made("dev_theirs", "board", PAGE);
    assert_eq!(rounds.quiet(), 1);
    assert!(rounds.covers(taken_up));
    assert_eq!(rounds.quiet(), 0);
}

#[test]
fn a_date_ahead_from_another_computer_never_moves_what_is_kept_past_now() {
    let rounds = Rounds::new();
    rounds.quiet();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let ahead = ulid::Ulid::from_parts(now() + 3_600_000, 7);
    let d = TaskAdd::new("Review the change", "a0");
    let add = vec![Op::TaskAdd { id: ahead, d }];
    rounds.room.write("dev_theirs", Some("board"), add);
    assert_eq!(rounds.quiet(), 0);
    assert!(offered(&rounds.aside) <= Some(now()));
}

#[test]
fn a_log_stamped_ahead_of_the_clock_is_not_said_again_each_round() {
    let rounds = Rounds::new();
    rounds.quiet();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let mine = rounds.makes();
    let all = crate::store::read_all(&rounds.store).unwrap();
    let mut ahead = all.last().unwrap().clone();
    ahead.timestamp = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    let task = ulid::Ulid::generate();
    let d = TaskAdd::new("Review the change", "a0");
    (ahead.device, ahead.batch) = (id("dev_mine"), None);
    ahead.via = Some(crate::agent::through_plugin("board"));
    ahead.op = Op::TaskAdd { id: task, d };
    let mut store = Store::open(&rounds.store, id("dev_mine")).unwrap();
    store.write_event(&ahead).unwrap();

    assert_eq!(rounds.quiet(), 1);
    assert!(rounds.covers(mine) && rounds.covers(task));
    assert_eq!(rounds.quiet(), 0);
}

#[test]
fn an_assistant_made_while_a_round_runs_counts_as_it_ends() {
    let rounds = Rounds::new();
    rounds.quiet();
    let state = rounds.room.state();
    let round = rounds.round(&state);
    std::thread::sleep(std::time::Duration::from_millis(5));
    let mine = rounds.room.made("dev_new", "board", PAGE);
    drop(round);
    assert!(rounds.covers(mine));
}

#[test]
fn a_log_that_cannot_be_read_back_far_enough_is_said_again_once() {
    let rounds = Rounds::new();
    rounds.quiet();
    let mine = rounds.makes();
    let long = "a word ".repeat(READ_BACK as usize / 7 / 4);
    for _ in 0..5 {
        rounds.room.write("dev_mine", None, plain(&long));
    }
    assert_eq!(rounds.quiet(), 1, "what lies further back is not known");
    assert!(rounds.covers(mine));
    assert_eq!(rounds.quiet(), 0);
    rounds.room.write("dev_mine", None, plain(&long.repeat(5)));
    assert_eq!(rounds.quiet(), 0, "one line as long as that is read whole");

    std::thread::sleep(std::time::Duration::from_millis(5));
    let active = rounds
        .room
        .paths
        .store()
        .join("dev_mine")
        .join("active.tisty");
    let mut whole = std::fs::read(&active).unwrap();
    whole.extend(b"{\"v\":1,\"ts\":");
    std::fs::write(&active, whole).unwrap();
    let mine = rounds.room.paths.store().join("dev_mine");
    let until = offered(&rounds.aside).unwrap();
    assert_eq!(
        left_out(&mine, until, u64::MAX),
        Some(0),
        "a line cut short"
    );
    assert_eq!(left_out(&mine.join("none"), until, u64::MAX), None);
}
