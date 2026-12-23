//! Random runs of task work against the real store, set beside a plain model of what it should
//! hold. An act the model calls invalid is sent all the same, and must change nothing.
//!
//! Closing a task that is already closed is valid here: the store lets the last word stand, and
//! the callers are the ones that ask the person first.

use crate::rig;

use std::collections::BTreeMap;

use proptest::prelude::*;
use rig::Rig;
use tisty_core::event::{ListAdd, LogAdd, Resolve, StepAdd, StepRef, TaskAdd, TaskMove, TaskPatch};
use tisty_core::model::Status;
use tisty_core::{Op, State};
use ulid::Ulid;

const SLOTS: usize = 10;
const LISTS: usize = 2;

fn task_id(n: usize) -> Ulid {
    Ulid::from_parts(1_000 + n as u64, 7)
}

fn list_id(n: usize) -> Ulid {
    Ulid::from_parts(500 + n as u64, 7)
}

fn made_up(n: u64) -> Ulid {
    Ulid::from_parts(9_000 + n, 7)
}

#[derive(Debug, Clone)]
enum Act {
    Create,
    AddStep { t: usize, text: String },
    Tick { t: usize, s: usize },
    Untick { t: usize, s: usize },
    DropStep { t: usize, s: usize },
    Hang { t: usize, whole: usize },
    Free { t: usize },
    Finish { t: usize },
    Cancel { t: usize },
    Word { t: usize, drop: bool },
    Reopen { t: usize },
    Note { t: usize, text: String },
    Shelve { t: usize, list: Option<usize> },
    Retitle { t: usize, title: String },
}

fn slot() -> impl Strategy<Value = usize> {
    0..SLOTS
}

fn words() -> impl Strategy<Value = String> {
    "[a-z]{1,8}( [a-z]{1,8}){0,2}"
}

fn act() -> impl Strategy<Value = Act> {
    prop_oneof![
        4 => Just(Act::Create),
        4 => (slot(), words()).prop_map(|(t, text)| Act::AddStep { t, text }),
        3 => (slot(), 0..4usize).prop_map(|(t, s)| Act::Tick { t, s }),
        2 => (slot(), 0..4usize).prop_map(|(t, s)| Act::Untick { t, s }),
        1 => (slot(), 0..4usize).prop_map(|(t, s)| Act::DropStep { t, s }),
        4 => (slot(), slot()).prop_map(|(t, whole)| Act::Hang { t, whole }),
        1 => slot().prop_map(|t| Act::Free { t }),
        2 => slot().prop_map(|t| Act::Finish { t }),
        2 => slot().prop_map(|t| Act::Cancel { t }),
        1 => (slot(), any::<bool>()).prop_map(|(t, drop)| Act::Word { t, drop }),
        2 => slot().prop_map(|t| Act::Reopen { t }),
        2 => (slot(), words()).prop_map(|(t, text)| Act::Note { t, text }),
        1 => (slot(), proptest::option::of(0..LISTS)).prop_map(|(t, list)| Act::Shelve { t, list }),
        1 => (slot(), words()).prop_map(|(t, title)| Act::Retitle { t, title }),
    ]
}

/// What anybody can read of a task, and all the model keeps of it.
#[derive(Debug, Clone, PartialEq)]
struct Seen {
    title: String,
    status: Status,
    list: Option<Ulid>,
    whole: Option<Ulid>,
    steps: Vec<(String, bool)>,
    notes: Vec<String>,
    word: Option<bool>,
}

fn read(state: &State) -> BTreeMap<Ulid, Seen> {
    state
        .tasks
        .iter()
        .map(|(id, task)| {
            let seen = Seen {
                title: task.title.clone(),
                status: task.status,
                list: task.list,
                whole: task.part_of,
                steps: task
                    .steps
                    .iter()
                    .map(|s| (s.text.clone(), s.done))
                    .collect(),
                notes: task.log.iter().map(|n| n.body.clone()).collect(),
                word: task.resolved.as_ref().map(|r| r.drop),
            };
            (*id, seen)
        })
        .collect()
}

#[derive(Default)]
struct Model {
    seen: BTreeMap<Ulid, Seen>,
    made: Vec<Ulid>,
    step_ids: BTreeMap<Ulid, Vec<Ulid>>,
    counter: u64,
}

impl Model {
    fn at(&self, t: usize) -> Option<Ulid> {
        self.made.get(t).copied()
    }

    fn open(&self, id: Ulid) -> bool {
        self.seen.get(&id).is_some_and(|s| s.status == Status::Open)
    }

    fn next(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    fn has_parts(&self, id: Ulid) -> bool {
        self.seen.values().any(|s| s.whole == Some(id))
    }

    fn may_hold(&self, part: Ulid, whole: Ulid) -> bool {
        part != whole
            && self.seen.contains_key(&part)
            && self.seen.get(&whole).is_some_and(|w| w.whole.is_none())
            && !self.has_parts(part)
    }

    /// Open parts go with the whole that ends, so one undo takes them all back. A part the
    /// assistant said was done is confirmed with its whole instead of being let go.
    fn close_open_parts(&mut self, whole: Ulid, finishing: bool) {
        for one in self.seen.values_mut().filter(|s| s.whole == Some(whole)) {
            if one.status == Status::Open {
                one.status = if finishing && one.word == Some(false) {
                    Status::Done
                } else {
                    Status::Dropped
                };
            }
        }
    }

    fn create(&mut self) -> Vec<Op> {
        let n = self.made.len();
        let id = task_id(n);
        let title = format!("task {n}");
        self.made.push(id);
        self.step_ids.insert(id, Vec::new());
        self.seen.insert(
            id,
            Seen {
                title: title.clone(),
                status: Status::Open,
                list: None,
                whole: None,
                steps: Vec::new(),
                notes: Vec::new(),
                word: None,
            },
        );
        vec![Op::TaskAdd {
            id,
            d: TaskAdd::new(title, format!("{n:06}")),
        }]
    }

    /// The ops the act asks the store for, and whether the model took it as valid.
    fn play(&mut self, act: &Act, state: &State) -> (Vec<Op>, bool) {
        match act {
            Act::Create => (self.create(), true),
            Act::AddStep { .. } | Act::Tick { .. } | Act::Untick { .. } | Act::DropStep { .. } => {
                self.steps(act)
            }
            Act::Hang { .. } | Act::Free { .. } | Act::Shelve { .. } => self.placing(act),
            Act::Finish { .. } | Act::Cancel { .. } | Act::Word { .. } | Act::Reopen { .. } => {
                self.closing(act, state)
            }
            Act::Note { .. } | Act::Retitle { .. } => self.saying(act),
        }
    }

    fn steps(&mut self, act: &Act) -> (Vec<Op>, bool) {
        match act {
            Act::AddStep { t, text } => {
                let Some(id) = self.at(*t) else {
                    let step = StepAdd {
                        step: made_up(0),
                        text: text.clone(),
                        order: "000000".into(),
                    };
                    return (
                        vec![Op::StepAdd {
                            id: made_up(1),
                            d: step,
                        }],
                        false,
                    );
                };
                let n = self.next();
                let step = Ulid::from_parts(2_000 + n, 9);
                self.step_ids.get_mut(&id).unwrap().push(step);
                self.seen
                    .get_mut(&id)
                    .unwrap()
                    .steps
                    .push((text.clone(), false));
                let d = StepAdd {
                    step,
                    text: text.clone(),
                    order: format!("{n:06}"),
                };
                (vec![Op::StepAdd { id, d }], true)
            }
            Act::Tick { t, s } | Act::Untick { t, s } | Act::DropStep { t, s } => {
                let id = self.at(*t).unwrap_or_else(|| made_up(2));
                let step = self.step_ids.get(&id).and_then(|all| all.get(*s)).copied();
                let d = StepRef {
                    step: step.unwrap_or_else(|| made_up(3)),
                };
                let op = match act {
                    Act::Tick { .. } => Op::StepDone { id, d },
                    Act::Untick { .. } => Op::StepUndone { id, d },
                    _ => Op::StepRemove { id, d },
                };
                if step.is_none() {
                    return (vec![op], false);
                }
                let seen = self.seen.get_mut(&id).unwrap();
                match act {
                    Act::Tick { .. } => seen.steps[*s].1 = true,
                    Act::Untick { .. } => seen.steps[*s].1 = false,
                    _ => {
                        seen.steps.remove(*s);
                        self.step_ids.get_mut(&id).unwrap().remove(*s);
                    }
                }
                (vec![op], true)
            }
            _ => unreachable!(),
        }
    }

    fn placing(&mut self, act: &Act) -> (Vec<Op>, bool) {
        let moving = |id: Ulid, d: TaskMove| vec![Op::TaskMove { id, d }];
        let part_of = |whole: Option<Ulid>| TaskMove {
            list: None,
            order: None,
            part_of: Some(whole),
        };
        match act {
            Act::Hang { t, whole } => {
                let id = self.at(*t).unwrap_or_else(|| made_up(4));
                let over = self.at(*whole).unwrap_or_else(|| made_up(5));
                let ops = moving(id, part_of(Some(over)));
                if !self.may_hold(id, over) {
                    return (ops, false);
                }
                self.seen.get_mut(&id).unwrap().whole = Some(over);
                (ops, true)
            }
            Act::Free { t } => {
                let id = self.at(*t).unwrap_or_else(|| made_up(6));
                let ops = moving(id, part_of(None));
                match self.seen.get_mut(&id) {
                    Some(one) => one.whole = None,
                    None => return (ops, false),
                }
                (ops, true)
            }
            Act::Shelve { t, list } => {
                let id = self.at(*t).unwrap_or_else(|| made_up(7));
                let list = list.map(list_id);
                let ops = moving(
                    id,
                    TaskMove {
                        list: Some(list),
                        order: None,
                        part_of: None,
                    },
                );
                match self.seen.get_mut(&id) {
                    Some(one) => one.list = list,
                    None => return (ops, false),
                }
                (ops, true)
            }
            _ => unreachable!(),
        }
    }

    fn closing(&mut self, act: &Act, state: &State) -> (Vec<Op>, bool) {
        let (Act::Finish { t } | Act::Cancel { t } | Act::Word { t, .. } | Act::Reopen { t }) = act
        else {
            unreachable!()
        };
        let id = self.at(*t).unwrap_or_else(|| made_up(8));
        let was_open = self.open(id);
        match act {
            Act::Finish { .. } => {
                let now = jiff::Timestamp::now().in_tz("UTC").unwrap();
                let exists = self.seen.contains_key(&id);
                if exists {
                    self.close_open_parts(id, true);
                    self.seen.get_mut(&id).unwrap().status = Status::Done;
                }
                (state.completing(id, now), exists)
            }
            Act::Cancel { .. } => {
                let mut ops: Vec<Op> = state
                    .parts_of(id)
                    .filter(|part| part.status == Status::Open)
                    .map(|part| Op::TaskDrop { id: part.id })
                    .collect();
                ops.push(Op::TaskDrop { id });
                let exists = self.seen.contains_key(&id);
                if exists {
                    self.close_open_parts(id, false);
                    self.seen.get_mut(&id).unwrap().status = Status::Dropped;
                }
                (ops, exists)
            }
            Act::Word { drop, .. } => {
                let mut said = Resolve::new(made_up(9));
                said.drop = *drop;
                if was_open {
                    self.seen.get_mut(&id).unwrap().word = Some(*drop);
                }
                (vec![Op::TaskResolve { id, d: said }], was_open)
            }
            _ => {
                let exists = self.seen.contains_key(&id);
                if let Some(one) = self.seen.get_mut(&id) {
                    one.status = Status::Open;
                    one.word = None;
                }
                (state.reopening(id), exists)
            }
        }
    }

    fn saying(&mut self, act: &Act) -> (Vec<Op>, bool) {
        match act {
            Act::Note { t, text } => {
                let id = self.at(*t).unwrap_or_else(|| made_up(10));
                let n = self.next();
                let op = Op::TaskLog {
                    id,
                    d: LogAdd::new(Ulid::from_parts(3_000 + n, 5), text.clone()),
                };
                match self.seen.get_mut(&id) {
                    Some(one) => one.notes.push(text.clone()),
                    None => return (vec![op], false),
                }
                (vec![op], true)
            }
            Act::Retitle { t, title } => {
                let id = self.at(*t).unwrap_or_else(|| made_up(11));
                let d = TaskPatch {
                    title: Some(title.clone()),
                    ..TaskPatch::default()
                };
                match self.seen.get_mut(&id) {
                    Some(one) => one.title.clone_from(title),
                    None => return (vec![Op::TaskUpdate { id, d }], false),
                }
                (vec![Op::TaskUpdate { id, d }], true)
            }
            _ => unreachable!(),
        }
    }
}

fn lists() -> Vec<Op> {
    (0..LISTS)
        .map(|n| Op::ListAdd {
            id: list_id(n),
            d: ListAdd {
                name: format!("list {n}"),
                order: format!("{n:02}"),
                color: None,
            },
        })
        .collect()
}

/// A part has a whole that is there, a whole is never a part, and nothing is its own whole.
fn well_nested(read: &BTreeMap<Ulid, Seen>) -> Result<(), String> {
    for (id, one) in read {
        let Some(whole) = one.whole else { continue };
        let Some(above) = read.get(&whole) else {
            return Err(format!("{id} is part of {whole}, which is not there"));
        };
        if whole == *id || above.whole.is_some() {
            return Err(format!(
                "{id} sits under {whole}, which is itself under another"
            ));
        }
    }
    Ok(())
}

fn run(acts: &[Act]) -> Result<(), TestCaseError> {
    let mut rig = Rig::new();
    rig.write(lists());
    let mut model = Model::default();
    for (at, act) in acts.iter().enumerate() {
        let before = read(&rig.live);
        let (ops, valid) = model.play(act, &rig.live);
        rig.write(ops);
        let now = read(&rig.live);
        if !valid {
            prop_assert_eq!(
                &now,
                &before,
                "act {} {:?} was refused and still changed something",
                at,
                act
            );
        }
        prop_assert_eq!(&now, &model.seen, "after act {} {:?}", at, act);
    }
    prop_assert!(
        well_nested(&model.seen).is_ok(),
        "{:?}",
        well_nested(&model.seen)
    );
    prop_assert_eq!(model.seen.len(), model.made.len(), "something went missing");
    prop_assert_eq!(
        read(&rig.on_disk()),
        model.seen.clone(),
        "the disk says something else"
    );
    rig.stays_inside();
    prop_assert_eq!(
        read(&rig.reopened()),
        model.seen,
        "it reads differently once opened again"
    );
    Ok(())
}

proptest! {
    #![proptest_config(rig::cases())]

    #[test]
    fn the_store_keeps_what_the_model_keeps(acts in proptest::collection::vec(act(), 20..=60)) {
        run(&acts)?;
    }
}

/// Seed that failed in CI: a part the assistant said was done is confirmed when its whole is
/// finished, not dropped with it.
#[test]
fn a_part_said_done_is_confirmed_with_its_whole() {
    let acts = [
        Act::Create,
        Act::Create,
        Act::Hang { t: 0, whole: 1 },
        Act::Word { t: 0, drop: false },
        Act::Finish { t: 1 },
    ];
    run(&acts).unwrap();
}
