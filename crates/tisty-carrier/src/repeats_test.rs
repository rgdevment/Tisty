use std::collections::BTreeSet;

use proptest::prelude::*;
use tisty_core::api::mcp::agent::through_plugin;
use tisty_core::api::syncing::repeated;
use tisty_core::api::tasks::sourced;
use tisty_core::event::{DeviceKind, LogAdd};
use tisty_core::{State, TaskId};

use super::*;

const PLUGIN: &str = "open-pulls";

fn page(at: usize) -> String {
    format!("https://github.com/ana/calendar/pull/{at}")
}

struct Seat {
    desk: Desk,
    agent: DeviceId,
}

impl Seat {
    fn at(setting: &Setting, device: &str) -> Self {
        Self {
            desk: desk(setting, device),
            agent: DeviceId(format!("{device}_agent")),
        }
    }

    fn seats_its_agent(&self) {
        let d = self.agent.clone();
        let k = Some(DeviceKind::Agent);
        self.speaks(None, vec![Op::DeviceJoin { d, k, p: None }]);
    }

    fn agent_key(&self) -> Option<SigningKey> {
        tisty_core::signing::mine(&self.desk.paths(), &self.agent)
    }

    fn vouches_for(&self, other: &Seat) {
        self.desk.vouches_for(&other.desk);
        if let Some(shown) = other.agent_key().as_ref().map(tisty_core::signing::shown) {
            self.desk.confirm(&other.agent, &shown);
        }
    }

    fn speaks(&self, via: Option<String>, ops: Vec<Op>) {
        let key = self.agent_key();
        if let Some(shown) = key.as_ref().map(tisty_core::signing::shown) {
            self.desk.confirm(&self.agent, &shown);
        }
        Store::open(self.desk.here.data.join(STORE), self.agent.clone())
            .unwrap()
            .signing_with(key)
            .speaking_through(via)
            .append_batch(ops)
            .unwrap();
    }

    fn state(&self) -> State {
        State::replay(&tisty_core::store::read_all(self.desk.here.data.join(STORE)).unwrap())
    }

    /// As `tasks.create` does with a source: only what no task here comes from is made.
    fn makes(&self, of: usize) -> Option<TaskId> {
        let from = page(of);
        if sourced::already(&self.state(), &from).is_some() {
            return None;
        }
        let id = Ulid::generate();
        let mut d = TaskAdd::new("Review the change", "a0");
        d.source = Some(from);
        d.for_person = true;
        self.speaks(Some(through_plugin(PLUGIN)), vec![Op::TaskAdd { id, d }]);
        // Made in the same instant as a round, one could be taken for older than it.
        std::thread::sleep(Duration::from_millis(2));
        Some(id)
    }

    fn notes(&self, id: TaskId) {
        let d = LogAdd::new(Ulid::generate(), "Mine");
        self.desk.store().append(Op::TaskLog { id, d }).unwrap();
    }

    fn standing(&self, of: usize) -> BTreeSet<TaskId> {
        let from = page(of);
        self.state()
            .tasks
            .values()
            .filter(|task| task.source.as_deref() == Some(&*from) && !task.folded())
            .map(|task| task.id)
            .collect()
    }

    fn carries(&self, carrier: &Shared, way: Way) -> Result<Moved, Trouble> {
        std::thread::sleep(Duration::from_millis(2));
        let mut saying = |far| {
            if let crate::Reached::Repeated(tasks) = far {
                let paths = self.desk.paths();
                repeated::let_go(&paths, &self.desk.whose(), &self.agent, &tasks).unwrap();
            }
        };
        carrier.carry(
            &self.desk.here,
            Round {
                way,
                alive: &[],
                holds: Holds::Everywhere,
                saying: &mut saying,
            },
        )
    }

    fn round(&self, way: Way) {
        self.carries(&self.desk.carrier, way).unwrap();
    }
}

fn seats(setting: &Setting, many: usize) -> Vec<Seat> {
    let all: Vec<Seat> = (0..many)
        .map(|at| Seat::at(setting, &format!("dev_{}", (b'a' + at as u8) as char)))
        .collect();
    for one in &all {
        for other in all.iter().filter(|other| other.agent != one.agent) {
            one.vouches_for(other);
        }
    }
    all[0].desk.wrote("what opened the store");
    for one in &all {
        one.round(Way::Both);
        one.seats_its_agent();
    }
    settles(&all);
    all
}

fn settles(all: &[Seat]) {
    for _ in 0..4 {
        for one in all {
            one.round(Way::Both);
        }
    }
}

#[test]
fn the_one_that_had_not_left_goes_and_every_computer_keeps_the_same() {
    for setting in settings() {
        let who = &setting.name;
        let all = seats(&setting, 3);
        let kept = all[0].makes(1).unwrap();
        all[1].makes(1).unwrap();
        all[2].makes(1).unwrap();
        all[0].round(Way::Both);
        settles(&all);

        for one in &all {
            assert_eq!(one.standing(1), BTreeSet::from([kept]), "{who}");
            assert_eq!(one.makes(1), None, "{who}");
            assert_eq!(
                sourced::already(&one.state(), &page(1)),
                Some(kept),
                "{who}"
            );
        }
    }
}

#[test]
fn two_that_had_both_left_both_stay() {
    for setting in settings() {
        let who = &setting.name;
        let all = seats(&setting, 2);
        let two = BTreeSet::from([all[0].makes(1).unwrap(), all[1].makes(1).unwrap()]);
        all[1].round(Way::Push);
        all[0].round(Way::Push);
        settles(&all);
        for one in &all {
            assert_eq!(one.standing(1), two, "{who}");
        }
    }
}

#[test]
fn one_that_anybody_touched_stays_beside_the_other() {
    for setting in settings() {
        let who = &setting.name;
        let all = seats(&setting, 2);
        let theirs = all[0].makes(1).unwrap();
        let mine = all[1].makes(1).unwrap();
        all[1].notes(mine);
        all[0].round(Way::Both);
        settles(&all);
        for one in &all {
            assert_eq!(one.standing(1), BTreeSet::from([theirs, mine]), "{who}");
        }
    }
}

#[test]
fn a_round_cut_while_it_sends_counts_what_it_was_sending_as_gone_out() {
    let cut = || Hitch::Unreachable(Some(crate::Cause::Blocked), "no network".into());
    for setting in settings().into_iter().skip(1) {
        let who = &setting.name;
        let all = seats(&setting, 2);
        for passing in 0..6 {
            let of = passing + 1;
            let mine = all[1].makes(of).unwrap();
            counting(&setting).fail_after(passing, cut());
            let _ = all[1].carries(&all[1].desk.carrier, Way::Both);
            let theirs = all[0].makes(of);
            settles(&all);

            let there = all[0].standing(of);
            assert_eq!(all[1].standing(of), there, "{who} {passing}");
            assert!(there.contains(&mine) || theirs.is_some(), "{who} {passing}");
            assert!(!there.is_empty(), "{who} {passing}");
        }
    }
}

#[test]
fn one_sent_to_a_place_left_since_never_goes_from_the_next() {
    let (before, after) = (settings().remove(0), settings().remove(0));
    let all = seats(&before, 2);
    let theirs = all[0].makes(1).unwrap();
    let mine = all[1].makes(1).unwrap();
    all[1].round(Way::Push);

    let Place::Folder(at) = &after.place else {
        unreachable!("the first setting is a folder");
    };
    let next: Shared = Arc::new(Folder::at(at.clone()));
    for _ in 0..4 {
        for one in &all {
            one.carries(&next, Way::Both).unwrap();
        }
    }
    for one in &all {
        assert_eq!(one.standing(1), BTreeSet::from([theirs, mine]));
    }
}

#[test]
fn with_what_was_kept_of_the_rounds_lost_both_stay() {
    for setting in settings() {
        let who = &setting.name;
        let all = seats(&setting, 2);
        let theirs = all[0].makes(1).unwrap();
        let mine = all[1].makes(1).unwrap();
        all[0].round(Way::Both);
        std::fs::remove_dir_all(&all[1].desk.here.aside).unwrap();
        settles(&all);
        for one in &all {
            assert_eq!(one.standing(1), BTreeSet::from([theirs, mine]), "{who}");
        }
    }
}

#[test]
fn a_round_with_nothing_of_a_plugin_to_send_leaves_what_is_kept_as_it_was() {
    for setting in settings() {
        let who = &setting.name;
        let all = seats(&setting, 2);
        settles(&all);
        let kept = || std::fs::read(all[1].desk.here.aside.join("offered")).unwrap();
        let was = kept();
        for way in [Way::Both, Way::Push, Way::Both] {
            all[1].round(way);
            assert_eq!(kept(), was, "{who}");
        }
        all[1].makes(1).unwrap();
        all[1].round(Way::Both);
        let now = kept();
        assert_ne!(now, was, "{who}");
        all[1].round(Way::Both);
        assert_eq!(kept(), now, "{who}");
    }
}

#[derive(Debug, Clone)]
enum Step {
    Makes(usize, usize),
    Notes(usize, usize),
    Round(usize, Way),
    Cut(usize),
    Loses(usize),
}

fn steps(machines: usize) -> impl Strategy<Value = Vec<Step>> {
    let way = prop_oneof![3 => Just(Way::Both), 1 => Just(Way::Push), 1 => Just(Way::Pull)];
    let step = prop_oneof![
        5 => (0..machines, 0usize..3).prop_map(|(at, of)| Step::Makes(at, of)),
        1 => (0..machines, 0usize..3).prop_map(|(at, of)| Step::Notes(at, of)),
        5 => (0..machines, way).prop_map(|(at, way)| Step::Round(at, way)),
        1 => (0usize..6).prop_map(Step::Cut),
        1 => (0..machines).prop_map(Step::Loses),
    ];
    proptest::collection::vec(step, 1..24)
}

fn no_page_is_left_without_its_task(
    kind: usize,
    lag: u64,
    machines: usize,
    steps: &[Step],
) -> Result<(), TestCaseError> {
    let room = tempfile::tempdir().unwrap();
    let remote = super::converge::provider(kind, lag, &room);
    let setting = Setting {
        name: format!("cloud over {}", remote.who()),
        room,
        place: Place::Cloud(remote.clone()),
    };
    let all: Vec<Seat> = (0..machines)
        .map(|at| Seat::at(&setting, &format!("dev_{}", (b'a' + at as u8) as char)))
        .collect();
    for one in &all {
        for other in all.iter().filter(|other| other.agent != one.agent) {
            one.vouches_for(other);
        }
    }
    all[0].desk.wrote("what opened the store");
    all[0].round(Way::Both);
    for _ in 0..=lag {
        let _ = all[0].carries(&all[0].desk.carrier, Way::Pull);
    }
    for one in &all[1..] {
        one.round(Way::Both);
    }
    for one in &all {
        one.seats_its_agent();
        one.round(Way::Both);
    }

    let (mut made, mut touched) = (BTreeSet::new(), BTreeSet::new());
    for step in steps {
        match step {
            Step::Makes(at, of) => {
                if all[*at].makes(*of).is_some() {
                    made.insert(*of);
                }
            }
            Step::Notes(at, of) => {
                if let Some(id) = all[*at].standing(*of).first() {
                    all[*at].notes(*id);
                    touched.insert((*of, *id));
                }
            }
            Step::Round(at, way) => {
                let one = &all[*at];
                let done = one.carries(&one.desk.carrier, *way);
                prop_assert!(done.is_ok(), "{}: a round failed: {done:?}", setting.name);
            }
            Step::Cut(after) => remote.fail_after(
                *after,
                Hitch::Unreachable(Some(crate::Cause::Blocked), "no network".into()),
            ),
            Step::Loses(at) => {
                let _ = std::fs::remove_dir_all(&all[*at].desk.here.aside);
            }
        }
    }
    for _ in 0..12 {
        for one in &all {
            let done = one.carries(&one.desk.carrier, Way::Both);
            prop_assert!(done.is_ok(), "{}: a round failed: {done:?}", setting.name);
        }
    }

    for of in made {
        let there = all[0].standing(of);
        prop_assert!(
            !there.is_empty(),
            "{}: page {of} lost its task",
            setting.name
        );
        for one in &all {
            prop_assert_eq!(&one.standing(of), &there, "{}", setting.name);
        }
    }
    for (of, id) in touched {
        prop_assert!(
            all[0].standing(of).contains(&id),
            "{}: one a person wrote in was let go",
            setting.name
        );
    }
    Ok(())
}

fn cases() -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|cases| cases.parse().ok())
        .unwrap_or(8)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), ..ProptestConfig::default() })]

    #[test]
    fn a_page_two_or_three_computers_made_always_keeps_a_task(
        kind in 0usize..8,
        lag in 0u64..3,
        (machines, steps) in (2usize..=3).prop_flat_map(|machines| (Just(machines), steps(machines))),
    ) {
        no_page_is_left_without_its_task(kind, lag, machines, &steps)?;
    }
}
