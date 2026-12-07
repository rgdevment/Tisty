use super::*;
use tisty_core::State;
use tisty_core::event::{DeviceId, Event, Op, RecordAdd, StepAdd, TaskAdd};
use tisty_core::model::{RecordStage, TaskId};

// After the date a task may be written on by anyone, as the core's own tests stamp theirs.
const AFTER_ANY_TASK: i64 = 1_794_441_600;

struct Tale {
    log: Vec<Event>,
    id: TaskId,
}

impl Tale {
    fn new() -> Self {
        let mut tale = Self {
            log: Vec::new(),
            id: TaskId::from_parts(5, 5),
        };
        let id = tale.id;
        tale.push(Op::TaskAdd {
            id,
            d: TaskAdd::new("Ship it", "a0"),
        });
        tale
    }

    fn push(&mut self, op: Op) {
        let at = AFTER_ANY_TASK + self.log.len() as i64;
        self.log.push(Event::new(
            DeviceId("dev_me".into()),
            jiff::Timestamp::from_second(at).unwrap(),
            op,
        ));
    }

    fn step(&mut self, step: Ulid) {
        let order = format!("a{:04}", self.log.len());
        self.push(Op::StepAdd {
            id: self.id,
            d: StepAdd {
                step,
                text: format!("Step {}", self.log.len()),
                order,
            },
        });
    }

    fn record(&mut self, record: Ulid, kind: RecordKind) {
        let d = RecordAdd::new(record, kind, "A record", RecordStage::Open);
        self.push(Op::TaskRecord { id: self.id, d });
    }

    fn task(&self) -> Task {
        State::replay(&self.log).tasks[&self.id].clone()
    }
}

#[test]
fn two_hundred_steps_made_in_one_burst_each_get_their_own_ref() {
    let mut tale = Tale::new();
    for _ in 0..200 {
        tale.step(Ulid::generate());
    }
    let task = tale.task();
    let refs = Refs::of(&task);

    let named: std::collections::BTreeSet<String> =
        task.steps.iter().map(|one| refs.of_id(one.id)).collect();

    assert_eq!(named.len(), 200);
    for step in &task.steps {
        let said = refs.of_id(step.id);
        assert_eq!(refs.step(&task, &said).map(|one| one.id), Some(step.id));
    }
}

#[test]
fn a_ref_starts_with_its_kind_and_ends_with_the_last_six_letters_of_the_id() {
    let mut tale = Tale::new();
    let (step, pr, issue, pending) = (
        Ulid::from_parts(10, 11),
        Ulid::from_parts(20, 22),
        Ulid::from_parts(30, 33),
        Ulid::from_parts(40, 44),
    );
    tale.step(step);
    tale.record(pr, RecordKind::Pr);
    tale.record(issue, RecordKind::Issue);
    tale.record(pending, RecordKind::Pending);
    let task = tale.task();
    let refs = Refs::of(&task);

    for (id, word) in [
        (step, "s"),
        (pr, "pr"),
        (issue, "issue"),
        (pending, "pending"),
    ] {
        let written = id.to_string().to_ascii_lowercase();
        assert_eq!(refs.of_id(id), format!("{word}-{}", &written[20..]));
    }
}

#[test]
fn two_ids_ending_alike_get_longer_and_different_refs() {
    let mut tale = Tale::new();
    let (first, second) = (Ulid::from_parts(10, 5), Ulid::from_parts(10, 5 | (1 << 40)));
    tale.step(first);
    tale.step(second);
    let task = tale.task();
    let refs = Refs::of(&task);

    let (one, other) = (refs.of_id(first), refs.of_id(second));

    assert_ne!(one, other);
    assert_eq!(one.len(), "s-".len() + 9, "{one}");
    assert_eq!(other.len(), "s-".len() + 9, "{other}");
    assert_eq!(refs.step(&task, &one).map(|step| step.id), Some(first));
    assert_eq!(refs.step(&task, &other).map(|step| step.id), Some(second));
}

#[test]
fn a_ref_is_found_whatever_its_case_and_the_spaces_around_it() {
    let mut tale = Tale::new();
    let step = Ulid::from_parts(10, 11);
    tale.step(step);
    let task = tale.task();
    let refs = Refs::of(&task);
    let said = refs.of_id(step);

    assert_eq!(
        refs.step(&task, &said.to_ascii_uppercase())
            .map(|one| one.id),
        Some(step)
    );
    assert_eq!(
        refs.step(&task, &format!("  {said}\n")).map(|one| one.id),
        Some(step)
    );
}

#[test]
fn a_ref_of_nothing_finds_nothing() {
    let mut tale = Tale::new();
    tale.step(Ulid::from_parts(10, 11));
    let task = tale.task();
    let refs = Refs::of(&task);

    assert!(refs.find(&task, "s-zzzzzz").is_none());
    assert!(refs.find(&task, "").is_none());
    assert_eq!(refs.of_id(Ulid::from_parts(99, 99)), "");
}

#[test]
fn a_record_ref_is_a_record_and_never_a_step() {
    let mut tale = Tale::new();
    let (step, pr) = (Ulid::from_parts(10, 11), Ulid::from_parts(20, 22));
    tale.step(step);
    tale.record(pr, RecordKind::Pr);
    let task = tale.task();
    let refs = Refs::of(&task);
    let said = refs.of_id(pr);

    assert!(matches!(refs.find(&task, &said), Some(Held::Record(one)) if one.id == pr));
    assert!(refs.step(&task, &said).is_none());
    assert!(matches!(
        refs.find(&task, &refs.of_id(step)),
        Some(Held::Step(_))
    ));
}
