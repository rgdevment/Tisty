use super::*;
use tisty_core::model::{DateSpec, Status};
use ulid::Ulid;

// Written as text, a case a line, so adding one is a line and never a copy of a test.
const TASKS: &str = "
2026-10-06  2026-12-04  open    underway
2026-10-06  -           open    late
-           2026-10-26  open    overdue
-           2026-10-29  open    due_soon
2026-10-27  -           open    today
2026-11-02  -           open    ahead
-           -           open    -
2026-10-06  2026-10-26  done    -
";

fn today() -> jiff::civil::Date {
    "2026-10-27".parse().unwrap()
}

fn day(raw: &str) -> Option<DateSpec> {
    (raw != "-").then(|| DateSpec::all_day(raw.parse().unwrap(), "UTC"))
}

fn filed() -> Vec<(Task, &'static str)> {
    TASKS
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let [on, due, open, reads] = line.split_whitespace().collect::<Vec<_>>()[..] else {
                panic!("a task has four columns: {line}");
            };
            let mut task = Task::new(Ulid::generate(), line, "a0");
            task.date = day(on);
            task.deadline = day(due);
            if open == "done" {
                task.status = Status::Done;
            }
            (task, reads)
        })
        .collect()
}

#[test]
fn an_assistant_reads_each_task_as_the_window_groups_it() {
    for (task, reads) in filed() {
        let said = standing_of(&task, today()).map(|how| json!(how));

        assert_eq!(said, (reads != "-").then(|| json!(reads)), "{}", task.title);
    }
}

#[test]
fn what_find_read_and_catch_up_hand_over_carries_the_standing() {
    let state = State::default();
    for (task, reads) in filed() {
        let told = brief(&task, &state, today());

        assert_eq!(
            told.get("standing").cloned(),
            (reads != "-").then(|| json!(reads)),
            "{}",
            task.title
        );
    }
}

#[test]
fn the_facts_line_says_each_fact_in_order_and_only_what_is_there() {
    let whole = json!({
        "title": "x",
        "tags": ["home", "#work"],
        "reminders": ["2030-01-01 09:00"],
        "source": "inbox",
        "parts": "1/3",
        "part_of": "Big",
        "said_not_doing": "yesterday",
        "said_done": "today",
        "for": "agent",
        "priority": "high",
        "standing": "due_soon",
        "deadline": "2030-02-01",
        "date": "2030-01-15",
    });

    assert_eq!(
        facts_line(&whole),
        "\ndate 2030-01-15 · deadline 2030-02-01 · due soon · priority high · for the agent · \
         said done today · said not doing yesterday · part of Big · parts 1/3 closed · \
         source inbox · reminders 2030-01-01 09:00 · tags #home #work"
    );
}

#[test]
fn the_facts_line_is_empty_when_nothing_was_kept() {
    assert_eq!(
        facts_line(&json!({ "title": "x", "tags": [], "reminders": [] })),
        ""
    );
    assert_eq!(facts_line(&json!({})), "");
}

#[test]
fn an_agents_drop_is_told_as_the_agents_and_the_persons_as_the_persons() {
    let mut task = Task::new(Ulid::generate(), "migrate the billing database", "a0");
    task.status = Status::Dropped;
    assert_eq!(
        how_it_ended(&task),
        "The person dropped it — they decided not to do it — and it is history"
    );

    task.dropped_by = Some(tisty_core::model::Owner::Person);
    assert!(how_it_ended(&task).starts_with("The person dropped it"));

    task.dropped_by = Some(tisty_core::model::Owner::Agent);
    assert_eq!(
        how_it_ended(&task),
        "An agent dropped it — the person never decided it — and it is history"
    );
    assert!(!how_it_ended(&task).contains("decided not to do it"));
}

#[test]
fn what_an_assistant_writes_on_a_task_deleted_meanwhile_is_refused_and_not_lost() {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    let device = |id: &str| tisty_core::event::DeviceId(id.into());
    let open = |id: &str| tisty_core::Store::open(paths.store(), device(id)).unwrap();
    let id = Ulid::generate();
    let note = || {
        vec![tisty_core::Op::TaskLog {
            id,
            d: tisty_core::event::LogAdd::new(Ulid::generate(), "the landlord moved the date"),
        }]
    };
    let made = tisty_core::Op::TaskAdd {
        id,
        d: tisty_core::event::TaskAdd::new("pay the rent", "a0"),
    };
    let mut agent = open("dev_agent");
    agent.append_batch_tagged(vec![made], false, false).unwrap();
    assert!(landing(&mut agent, id, note()).is_ok());

    let gone = vec![tisty_core::Op::TaskDelete { id }];
    open("dev_person")
        .append_batch_tagged(gone, false, false)
        .unwrap();
    let before = agent.read_all().unwrap().len();
    let Err(Refused::Tool(said)) = landing(&mut agent, id, note()) else {
        panic!("a note on a task that went has to be refused");
    };
    assert!(said.contains("was erased"), "{said}");
    assert_eq!(agent.read_all().unwrap().len(), before);
}

#[test]
fn a_note_for_the_page_of_a_task_deleted_meanwhile_is_refused_and_leaves_no_page() {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    let device = |id: &str| tisty_core::event::DeviceId(id.into());
    let open = |id: &str| tisty_core::Store::open(paths.store(), device(id)).unwrap();
    let mut agent = open("dev_agent");
    let mut made = |title: &str| {
        let id = Ulid::generate();
        let d = tisty_core::event::TaskAdd::new(title, "a0");
        let add = vec![tisty_core::Op::TaskAdd { id, d }];
        agent.append_batch_tagged(add, false, false).unwrap();
        id
    };
    let (gone, stands) = (made("pay the rent"), made("call the landlord"));
    let before = State::replay(&agent.read_all().unwrap());
    let delete = vec![tisty_core::Op::TaskDelete { id: gone }];
    open("dev_person")
        .append_batch_tagged(delete, false, false)
        .unwrap();

    let long = "the date moved ".repeat(320);
    for (replace, body) in [
        (false, "the date moved"),
        (true, "the date moved"),
        (false, &long),
    ] {
        let said = super::super::task_notes::noted_on_page(
            &paths,
            &before,
            &mut agent,
            gone,
            body,
            None,
            (replace, None),
        );
        let Err(Refused::Tool(said)) = said else {
            panic!("a note for a task that went has to be refused");
        };
        assert!(said.contains("was erased"), "{said}");
    }
    assert!(tisty_core::api::documents::docs::all(&paths.docs()).is_empty());

    let kept = super::super::task_notes::noted_on_page(
        &paths,
        &before,
        &mut agent,
        stands,
        "the date moved",
        None,
        (false, None),
    );
    assert!(kept.is_ok(), "one that stands takes it");
}
