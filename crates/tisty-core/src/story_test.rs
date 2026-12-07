use super::*;
use crate::event::{Body, LogAdd, StepAdd, StepRef, TaskAdd, TaskMove, TaskPatch};
use ulid::Ulid;

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(crate::state::ANY_TASK_FROM.as_second() + seconds).unwrap()
}

fn here() -> DeviceId {
    DeviceId("dev_here".into())
}

fn event(seconds: i64, op: Op) -> Event {
    Event::new(here(), at(seconds), op)
}

fn day(text: &str) -> DateSpec {
    DateSpec::all_day(text.parse().unwrap(), "UTC")
}

fn born(id: TaskId, title: &str) -> Event {
    event(
        0,
        Op::TaskAdd {
            id,
            d: TaskAdd::new(title, "a0"),
        },
    )
}

fn patched(seconds: i64, id: TaskId, d: TaskPatch) -> Event {
    event(seconds, Op::TaskUpdate { id, d })
}

fn chapters(story: &Story) -> Vec<&Chapter> {
    story.pages.iter().map(|page| &page.chapter).collect()
}

#[test]
fn a_deadline_that_moves_twice_keeps_both_moves() {
    let id = Ulid::generate();
    let log = vec![
        born(id, "ship the release"),
        patched(
            10,
            id,
            TaskPatch {
                deadline: Some(Some(day("2026-08-12"))),
                ..Default::default()
            },
        ),
        patched(
            20,
            id,
            TaskPatch {
                deadline: Some(Some(day("2026-08-19"))),
                ..Default::default()
            },
        ),
    ];

    let told = story(&log, id);

    assert!(matches!(
        chapters(&told)[2],
        Chapter::Bounded {
            from: Some(_),
            to: Some(_)
        }
    ));
    let Chapter::Bounded { from, to } = chapters(&told)[2] else {
        unreachable!()
    };
    assert_eq!(from.as_ref().unwrap().date(), "2026-08-12".parse().unwrap());
    assert_eq!(to.as_ref().unwrap().date(), "2026-08-19".parse().unwrap());
}

#[test]
fn what_the_task_carries_now_never_overwrites_what_it_carried_then() {
    let id = Ulid::generate();
    let log = vec![
        born(id, "call the plumber"),
        patched(
            10,
            id,
            TaskPatch {
                title: Some("call the plumber back".into()),
                ..Default::default()
            },
        ),
    ];

    let told = story(&log, id);

    assert!(matches!(chapters(&told)[0], Chapter::Born { title } if title == "call the plumber"));
    assert!(matches!(chapters(&told)[1], Chapter::Retitled { from, to }
            if from == "call the plumber" && to == "call the plumber back"));
}

#[test]
fn reordering_is_not_a_chapter() {
    let id = Ulid::generate();
    let log = vec![
        born(id, "buy bread"),
        event(
            10,
            Op::TaskMove {
                id,
                d: TaskMove {
                    part_of: None,
                    list: None,
                    order: Some("a5".into()),
                },
            },
        ),
    ];

    assert_eq!(story(&log, id).pages.len(), 1);
}

#[test]
fn a_step_is_told_with_the_words_it_had_when_it_was_ticked() {
    let id = Ulid::generate();
    let step = Ulid::generate();
    let log = vec![
        born(id, "ship the release"),
        event(
            10,
            Op::StepAdd {
                id,
                d: StepAdd {
                    step,
                    text: "sign the installer".into(),
                    order: "a0".into(),
                },
            },
        ),
        event(
            20,
            Op::StepDone {
                id,
                d: StepRef { step },
            },
        ),
    ];

    let told = story(&log, id);

    assert!(matches!(
        chapters(&told)[2],
        Chapter::Ticked { text } if text == "sign the installer"
    ));
}

#[test]
fn another_task_never_leaks_into_this_one() {
    let mine = Ulid::generate();
    let theirs = Ulid::generate();
    let log = vec![
        born(mine, "mine"),
        born(theirs, "theirs"),
        event(
            10,
            Op::TaskLog {
                id: theirs,
                d: LogAdd::new(Ulid::generate(), "not for this story"),
            },
        ),
    ];

    assert_eq!(story(&log, mine).pages.len(), 1);
}

#[test]
fn a_conversion_after_closing_is_a_chapter_and_taking_it_back_says_so() {
    let id = Ulid::generate();
    let convert = |seconds: i64, to: Option<Reading>| {
        patched(
            seconds,
            id,
            TaskPatch {
                read_as: Some(to),
                ..Default::default()
            },
        )
    };
    let mut back = convert(30, None);
    back.undo = true;
    let log = vec![
        born(id, "comprar pan"),
        event(10, Op::TaskDone { id, filled: false }),
        convert(20, Some(Reading::Trace)),
        convert(25, Some(Reading::Trace)),
        back,
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told),
        vec![
            &Chapter::Born {
                title: "comprar pan".into()
            },
            &Chapter::Closed,
            &Chapter::Converted {
                from: None,
                to: Some(Reading::Trace)
            },
            &Chapter::Converted {
                from: Some(Reading::Trace),
                to: None
            },
        ],
        "the same conversion twice is one chapter, and the undo is its own"
    );
    assert!(told.pages[3].undoing);
}

#[test]
fn a_conversion_an_assistant_wrote_is_no_chapter_because_it_never_landed() {
    let id = Ulid::generate();
    let agent = DeviceId("dev_agent".into());
    let mut joined = event(
        1,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent.clone();
    let mut theirs = patched(
        20,
        id,
        TaskPatch {
            read_as: Some(Some(Reading::Trace)),
            ..Default::default()
        },
    );
    theirs.device = agent;
    let log = vec![
        joined,
        born(id, "comprar pan"),
        event(10, Op::TaskDone { id, filled: false }),
        theirs,
    ];

    let told = story(&log, id);

    assert_eq!(
        told.pages.len(),
        2,
        "born and closed, nothing more: {:?}",
        chapters(&told)
    );
}

#[test]
fn opening_a_task_to_agents_is_a_chapter_and_shutting_it_another() {
    let id = Ulid::generate();
    let door = |seconds: i64, open: bool| {
        patched(
            seconds,
            id,
            TaskPatch {
                open_to_agents: Some(open),
                ..Default::default()
            },
        )
    };
    let agent = DeviceId("dev_agent".into());
    let mut joined = event(
        1,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent.clone();
    let mut theirs = door(15, true);
    theirs.device = agent;
    let log = vec![
        joined,
        born(id, "renew the certificate"),
        door(10, true),
        door(12, true),
        theirs,
        door(20, false),
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told),
        vec![
            &Chapter::Born {
                title: "renew the certificate".into()
            },
            &Chapter::Opened,
            &Chapter::Shut,
        ],
        "the same opening twice is one chapter, and an assistant's never landed"
    );
}

#[test]
fn an_assistants_plan_on_the_persons_task_is_a_chapter_and_its_close_is_not() {
    let id = Ulid::generate();
    let agent = DeviceId("dev_agent".into());
    let mut joined = event(
        1,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent.clone();
    let step = Ulid::generate();
    let planned = |seconds: i64| {
        let mut one = event(
            seconds,
            Op::StepAdd {
                id,
                d: crate::event::StepAdd {
                    step,
                    text: "pay".into(),
                    order: "a0".into(),
                },
            },
        );
        one.device = agent.clone();
        one
    };
    let mut closed = event(30, Op::TaskDone { id, filled: false });
    closed.device = agent.clone();
    let log = vec![
        joined,
        born(id, "renew the certificate"),
        planned(10),
        closed,
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told),
        vec![
            &Chapter::Born {
                title: "renew the certificate".into()
            },
            &Chapter::Planned { text: "pay".into() },
        ],
        "the step lands, the close never did: {:?}",
        chapters(&told)
    );
}

#[test]
fn undoing_is_a_move_of_its_own_and_says_so() {
    let id = Ulid::generate();
    let mut undone = event(20, Op::TaskReopen { id });
    undone.undo = true;

    let log = vec![
        born(id, "water the plants"),
        event(10, Op::TaskDone { id, filled: false }),
        undone,
    ];

    let told = story(&log, id);

    assert_eq!(told.pages.len(), 3, "nothing is hidden from a record");
    assert!(!told.pages[1].undoing);
    assert!(told.pages[2].undoing);
}

#[test]
fn a_story_reads_in_the_same_order_from_either_machine() {
    let id = Ulid::generate();
    let theirs = DeviceId("dev_other".into());
    let mut late = Event::new(theirs, at(10), Op::TaskDone { id, filled: false });
    late.seq = 1;

    let log = vec![late.clone(), born(id, "ship the release")];
    let backwards = vec![born(id, "ship the release"), late];

    assert_eq!(story(&log, id), story(&backwards, id));
    assert!(matches!(
        story(&log, id).pages[0].chapter,
        Chapter::Born { .. }
    ));
}

#[test]
fn every_kind_of_move_becomes_the_chapter_that_names_it() {
    let id = Ulid::generate();
    let step = Ulid::generate();
    let list = Ulid::generate();
    let log = vec![
        born(id, "ship the release"),
        patched(
            10,
            id,
            TaskPatch {
                priority: Some(crate::model::Priority::Do),
                ..Default::default()
            },
        ),
        event(
            20,
            Op::TaskMove {
                id,
                d: TaskMove {
                    part_of: None,
                    list: Some(Some(list)),
                    order: None,
                },
            },
        ),
        patched(
            30,
            id,
            TaskPatch {
                tags: Some(vec![crate::model::Tag::new("release").unwrap()]),
                ..Default::default()
            },
        ),
        patched(
            40,
            id,
            TaskPatch {
                repeat: Some(Some(crate::model::Repeat::due(crate::model::Cadence {
                    every: 1,
                    unit: crate::model::Unit::Week,
                }))),
                ..Default::default()
            },
        ),
        event(
            50,
            Op::StepAdd {
                id,
                d: StepAdd {
                    step,
                    text: "sign it".into(),
                    order: "a0".into(),
                },
            },
        ),
        event(
            60,
            Op::StepDone {
                id,
                d: StepRef { step },
            },
        ),
        event(
            70,
            Op::StepUndone {
                id,
                d: StepRef { step },
            },
        ),
        event(
            80,
            Op::StepText {
                id,
                d: crate::event::StepText {
                    step,
                    text: "sign the installer".into(),
                },
            },
        ),
        event(
            90,
            Op::StepRemove {
                id,
                d: StepRef { step },
            },
        ),
        event(
            100,
            Op::TaskLogEdit {
                id,
                d: crate::event::LogEdit {
                    entry: Ulid::generate(),
                    body: "rewritten".into(),
                },
            },
        ),
        event(110, Op::TaskDrop { id }),
        event(120, Op::TaskReopen { id }),
    ];

    let told = story(&log, id);
    let kinds: Vec<&Chapter> = chapters(&told);

    for wanted in [
        "Placed",
        "Filed",
        "Tagged",
        "Cadenced",
        "Planned",
        "Ticked",
        "Unticked",
        "Reworded",
        "Unplanned",
        "Rewrote",
        "Dropped",
        "Reopened",
    ] {
        assert!(
            kinds
                .iter()
                .any(|one| format!("{one:?}").starts_with(wanted)),
            "{wanted} never made it into the trail: {kinds:?}"
        );
    }
}

#[test]
fn a_step_ticked_without_ever_being_added_still_reads_as_a_chapter() {
    let id = Ulid::generate();
    let stray = Ulid::generate();
    let log = vec![
        born(id, "ship the release"),
        event(
            10,
            Op::StepDone {
                id,
                d: StepRef { step: stray },
            },
        ),
    ];

    let told = story(&log, id);

    assert!(
        matches!(chapters(&told)[1], Chapter::Ticked { text } if text.is_empty()),
        "a partial log still has to read, even if it reads thin"
    );
}

#[test]
fn an_emptied_description_is_a_chapter_but_an_empty_one_was_never_written() {
    let id = Ulid::generate();
    let log = vec![
        born(id, "renew the certificate"),
        event(
            10,
            Op::TaskDescribe {
                id,
                d: Body {
                    body: Some("   ".into()),
                },
            },
        ),
    ];

    assert_eq!(story(&log, id).pages.len(), 1);
}

fn by_agent(seconds: i64, op: Op) -> Event {
    let mut one = event(seconds, op);
    one.device = DeviceId("dev_agent".into());
    one
}

fn an_agent_filed(id: TaskId, step: StepId) -> Vec<Event> {
    vec![
        by_agent(
            1,
            Op::DeviceJoin {
                d: DeviceId("dev_agent".into()),
                k: Some(crate::event::DeviceKind::Agent),
                p: None,
            },
        ),
        by_agent(
            2,
            Op::TaskAdd {
                id,
                d: TaskAdd::new("migrate the reader", "a0"),
            },
        ),
        by_agent(
            3,
            Op::StepAdd {
                id,
                d: StepAdd {
                    step,
                    text: "read the old format".into(),
                    order: "a0".into(),
                },
            },
        ),
    ]
}

#[test]
fn a_tick_an_assistant_takes_back_is_a_chapter_as_it_landed() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let mut log = an_agent_filed(id, step);
    log.push(by_agent(
        4,
        Op::StepDone {
            id,
            d: StepRef { step },
        },
    ));
    log.push(by_agent(
        5,
        Op::StepUndone {
            id,
            d: StepRef { step },
        },
    ));

    let told = story(&log, id);

    assert!(
        matches!(chapters(&told).last(), Some(Chapter::Unticked { .. })),
        "{:?}",
        chapters(&told)
    );
}

#[test]
fn a_tick_the_person_gave_is_not_taken_back_in_the_trail_either() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let mut log = an_agent_filed(id, step);
    log.push(event(
        4,
        Op::StepDone {
            id,
            d: StepRef { step },
        },
    ));
    log.push(by_agent(
        5,
        Op::StepDone {
            id,
            d: StepRef { step },
        },
    ));
    log.push(by_agent(
        6,
        Op::StepUndone {
            id,
            d: StepRef { step },
        },
    ));

    let told = story(&log, id);

    assert!(
        !chapters(&told)
            .iter()
            .any(|one| matches!(one, Chapter::Unticked { .. })),
        "{:?}",
        chapters(&told)
    );
}

#[test]
fn an_entry_taken_out_is_not_quoted_back_from_the_trail() {
    let id = Ulid::generate();
    let entry = Ulid::generate();
    let log = vec![
        born(id, "renew the card"),
        event(
            5,
            Op::TaskLog {
                id,
                d: LogAdd::new(entry, "the bank pin is 4321"),
            },
        ),
        event(
            6,
            Op::TaskLogEdit {
                id,
                d: crate::event::LogEdit {
                    entry,
                    body: String::new(),
                },
            },
        ),
    ];

    let told = story(&log, id);

    assert!(
        !format!("{:?}", chapters(&told)).contains("4321"),
        "{:?}",
        chapters(&told)
    );
}

#[test]
fn the_trail_mends_what_the_replay_mends_and_leaves_a_closed_step_alone() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let mut log = an_agent_filed(id, step);
    log.push(by_agent(
        4,
        Op::StepText {
            id,
            d: crate::event::StepText {
                step,
                text: "read the old reader".into(),
            },
        },
    ));
    log.push(event(
        5,
        Op::StepDone {
            id,
            d: StepRef { step },
        },
    ));
    log.push(by_agent(
        6,
        Op::StepRemove {
            id,
            d: StepRef { step },
        },
    ));

    let told = story(&log, id);

    assert!(
        chapters(&told)
            .iter()
            .any(|one| matches!(one, Chapter::Reworded { .. })),
        "{:?}",
        chapters(&told)
    );
    assert!(
        !chapters(&told)
            .iter()
            .any(|one| matches!(one, Chapter::Unplanned { .. })),
        "{:?}",
        chapters(&told)
    );
}

fn paged(seconds: i64, id: TaskId, section: &str, change: crate::event::PageChange) -> Event {
    event(
        seconds,
        Op::TaskPaged {
            id,
            d: crate::event::Paged {
                section: section.into(),
                change,
            },
        },
    )
}

#[test]
fn writing_in_a_section_for_a_while_is_one_chapter_and_a_rename_is_told_as_one() {
    use crate::event::PageChange;
    let id = Ulid::generate();
    let log = vec![
        born(id, "Rina's booster"),
        paged(60, id, "Notes", PageChange::Written),
        paged(600, id, "Notes", PageChange::Written),
        paged(
            700,
            id,
            "Findings",
            PageChange::Renamed {
                from: "Notes".into(),
            },
        ),
        paged(800, id, "Findings", PageChange::Written),
        paged(4_000, id, "Findings", PageChange::Written),
    ];

    let told: Vec<Chapter> = story(&log, id)
        .pages
        .into_iter()
        .map(|page| page.chapter)
        .skip(1)
        .collect();

    assert_eq!(
        told,
        vec![
            Chapter::SectionWritten {
                section: "Notes".into()
            },
            Chapter::SectionRenamed {
                from: "Notes".into(),
                to: "Findings".into()
            },
            Chapter::SectionWritten {
                section: "Findings".into()
            },
            Chapter::SectionWritten {
                section: "Findings".into()
            },
        ]
    );
}

fn part_born(seconds: i64, id: TaskId, title: &str, whole: TaskId) -> Event {
    let mut d = TaskAdd::new(title, "a1");
    d.part_of = Some(whole);
    event(seconds, Op::TaskAdd { id, d })
}

fn hung(seconds: i64, id: TaskId, whole: Option<TaskId>) -> Event {
    event(
        seconds,
        Op::TaskMove {
            id,
            d: TaskMove {
                part_of: Some(whole),
                ..Default::default()
            },
        },
    )
}

#[test]
fn a_part_and_its_whole_each_tell_it_joined_and_let_go() {
    let whole = Ulid::generate();
    let part = Ulid::generate();
    let log = vec![
        born(whole, "move house"),
        part_born(10, part, "pack the books", whole),
        hung(20, part, None),
    ];

    assert_eq!(
        chapters(&story(&log, whole)),
        vec![
            &Chapter::Born {
                title: "move house".into()
            },
            &Chapter::PartJoined {
                part,
                title: "pack the books".into()
            },
            &Chapter::PartLoosened {
                part,
                title: "pack the books".into()
            },
        ]
    );
    assert_eq!(
        chapters(&story(&log, part)),
        vec![
            &Chapter::Born {
                title: "pack the books".into()
            },
            &Chapter::Joined {
                whole,
                title: "move house".into()
            },
            &Chapter::Loosened {
                whole,
                title: "move house".into()
            },
        ]
    );
    let pages = story(&log, part).pages;
    assert!(pages.iter().enumerate().all(|(n, page)| page.n == n));
}

#[test]
fn a_hanging_the_state_refused_is_no_chapter() {
    let whole = Ulid::generate();
    let holder = Ulid::generate();
    let held = Ulid::generate();
    let log = vec![
        born(whole, "move house"),
        born(holder, "paint the walls"),
        part_born(10, held, "buy paint", holder),
        hung(20, holder, Some(whole)),
    ];

    assert!(
        !chapters(&story(&log, holder))
            .iter()
            .any(|one| matches!(one, Chapter::Joined { .. }))
    );
    assert!(
        !chapters(&story(&log, whole))
            .iter()
            .any(|one| matches!(one, Chapter::PartJoined { .. }))
    );
}

#[test]
fn a_step_made_into_a_part_is_told_as_the_part_alone() {
    let whole = Ulid::generate();
    let part = Ulid::generate();
    let step = Ulid::generate();
    let log = vec![
        born(whole, "move house"),
        event(
            5,
            Op::StepAdd {
                id: whole,
                d: StepAdd {
                    step,
                    text: "pack the books".into(),
                    order: "a0".into(),
                },
            },
        ),
        part_born(10, part, "pack the books", whole),
        event(
            11,
            Op::StepRemove {
                id: whole,
                d: StepRef { step },
            },
        ),
    ];

    assert_eq!(
        chapters(&story(&log, whole)),
        vec![
            &Chapter::Born {
                title: "move house".into()
            },
            &Chapter::Planned {
                text: "pack the books".into()
            },
            &Chapter::PartJoined {
                part,
                title: "pack the books".into()
            },
        ]
    );
}

#[test]
fn a_second_step_of_the_same_name_taken_off_still_reads_as_taken_off() {
    let whole = Ulid::generate();
    let part = Ulid::generate();
    let (one, two) = (Ulid::generate(), Ulid::generate());
    let planned = |seconds, step| {
        event(
            seconds,
            Op::StepAdd {
                id: whole,
                d: StepAdd {
                    step,
                    text: "pack".into(),
                    order: "a0".into(),
                },
            },
        )
    };
    let gone = |seconds, step| {
        event(
            seconds,
            Op::StepRemove {
                id: whole,
                d: StepRef { step },
            },
        )
    };
    let log = vec![
        born(whole, "move house"),
        planned(1, one),
        planned(2, two),
        part_born(10, part, "pack", whole),
        gone(11, one),
        gone(12, two),
    ];

    let story = story(&log, whole);
    let told = chapters(&story);

    assert_eq!(
        told.iter()
            .filter(|chapter| matches!(chapter, Chapter::Unplanned { .. }))
            .count(),
        1
    );
}

#[test]
fn an_assistant_moving_the_persons_task_to_a_list_is_a_chapter() {
    let id = Ulid::generate();
    let list = Ulid::generate();
    let agent = DeviceId("dev_agent".into());
    let mut joined = event(
        1,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent.clone();
    let mut filed = event(
        10,
        Op::TaskMove {
            id,
            d: crate::event::TaskMove {
                list: Some(Some(list)),
                ..Default::default()
            },
        },
    );
    filed.device = agent;
    let log = vec![joined, born(id, "renew the certificate"), filed];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told),
        vec![
            &Chapter::Born {
                title: "renew the certificate".into()
            },
            &Chapter::Filed {
                from: None,
                to: Some(list),
            },
        ]
    );
}

#[test]
fn an_assistants_words_on_a_closed_task_of_the_persons_are_no_chapter() {
    let id = Ulid::generate();
    let agent = DeviceId("dev_agent".into());
    let mut joined = event(
        1,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent.clone();
    let mut described = event(
        20,
        Op::TaskDescribe {
            id,
            d: Body {
                body: Some("rewritten later".into()),
            },
        },
    );
    described.device = agent;
    let log = vec![
        joined,
        born(id, "renew the certificate"),
        event(10, Op::TaskDone { id, filled: false }),
        described,
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told),
        vec![
            &Chapter::Born {
                title: "renew the certificate".into()
            },
            &Chapter::Closed,
        ]
    );
}

fn an_agent_filed_for(id: TaskId, step: StepId, for_person: bool) -> Vec<Event> {
    let mut log = an_agent_filed(id, step);
    if let Op::TaskAdd { d, .. } = &mut log[1].op {
        d.for_person = for_person;
    }
    log
}

fn ticked_chapters(told: &Story) -> usize {
    chapters(told)
        .iter()
        .filter(|one| matches!(one, Chapter::Ticked { .. }))
        .count()
}

#[test]
fn a_tick_an_assistant_gave_on_its_own_task_is_a_chapter() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let mut log = an_agent_filed_for(id, step, false);
    log.push(by_agent(
        4,
        Op::StepDone {
            id,
            d: StepRef { step },
        },
    ));

    assert_eq!(ticked_chapters(&story(&log, id)), 1);
}

#[test]
fn a_tick_an_assistant_gave_on_a_task_it_filed_for_the_person_never_landed_so_it_is_no_chapter() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let mut log = an_agent_filed_for(id, step, true);
    log.push(by_agent(
        4,
        Op::StepDone {
            id,
            d: StepRef { step },
        },
    ));

    assert_eq!(ticked_chapters(&story(&log, id)), 0);
}

#[test]
fn the_persons_tick_on_a_task_an_assistant_filed_for_them_is_a_chapter() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let mut log = an_agent_filed_for(id, step, true);
    log.push(event(
        4,
        Op::StepDone {
            id,
            d: StepRef { step },
        },
    ));

    assert_eq!(ticked_chapters(&story(&log, id)), 1);
}

#[test]
fn the_flag_in_a_task_add_changes_nothing_in_how_it_is_born() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let plain = story(&an_agent_filed_for(id, step, false), id);
    let theirs = story(&an_agent_filed_for(id, step, true), id);

    assert_eq!(chapters(&plain), chapters(&theirs));
}

fn step_added(seconds: i64, id: TaskId, step: Ulid, text: &str) -> Event {
    event(
        seconds,
        Op::StepAdd {
            id,
            d: StepAdd {
                step,
                text: text.into(),
                order: format!("a{seconds}"),
            },
        },
    )
}

fn step_dropped(seconds: i64, id: TaskId, step: Ulid, why: &str) -> Event {
    event(
        seconds,
        Op::StepDrop {
            id,
            d: crate::event::StepDrop::new(step, why),
        },
    )
}

fn agent_joined() -> Event {
    let agent = DeviceId("dev_agent".into());
    let mut joined = event(
        1,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent;
    joined
}

fn as_agent(mut one: Event) -> Event {
    one.device = DeviceId("dev_agent".into());
    one
}

fn pr_record(record: Ulid, title: &str, stage: RecordStage) -> crate::event::RecordAdd {
    crate::event::RecordAdd::new(record, RecordKind::Pr, title, stage)
}

fn recording(seconds: i64, id: TaskId, d: crate::event::RecordAdd) -> Event {
    event(seconds, Op::TaskRecord { id, d })
}

#[test]
fn setting_a_step_aside_and_bringing_it_back_are_chapters() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        step_dropped(2, id, step, "not needed"),
        event(
            3,
            Op::StepUndrop {
                id,
                d: StepRef { step },
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told)[2..],
        [
            &Chapter::StepDropped {
                text: "write it".into(),
                why: "not needed".into()
            },
            &Chapter::StepUndropped {
                text: "write it".into()
            }
        ]
    );
}

#[test]
fn a_drop_that_did_not_land_writes_no_chapter() {
    let (id, done, gone) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, done, "write it"),
        event(
            2,
            Op::StepDone {
                id,
                d: StepRef { step: done },
            },
        ),
        step_dropped(3, id, done, "too late"),
        step_dropped(4, id, gone, "never existed"),
        event(
            5,
            Op::StepUndrop {
                id,
                d: StepRef { step: done },
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(told.pages.len(), 3, "{:?}", chapters(&told));
}

#[test]
fn a_tick_takes_the_drop_away_so_it_can_be_set_aside_again_after_unticking() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        step_dropped(2, id, step, "no"),
        event(
            3,
            Op::StepDone {
                id,
                d: StepRef { step },
            },
        ),
        event(
            4,
            Op::StepUndone {
                id,
                d: StepRef { step },
            },
        ),
        step_dropped(5, id, step, "no again"),
    ];

    let told = story(&log, id);
    let drops = chapters(&told)
        .into_iter()
        .filter(|one| matches!(one, Chapter::StepDropped { .. }))
        .count();

    assert_eq!(drops, 2);
}

#[test]
fn a_record_is_told_when_noted_restaged_and_taken_out() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        recording(1, id, pr_record(record, "Fix", RecordStage::Open)),
        recording(2, id, pr_record(record, "Fix", RecordStage::Open)),
        event(
            3,
            Op::RecordStage {
                id,
                d: crate::event::Restage {
                    record,
                    stage: RecordStage::Failed,
                    why: None,
                    branch: None,
                    commit: None,
                },
            },
        ),
        event(
            4,
            Op::RecordStage {
                id,
                d: crate::event::Restage {
                    record,
                    stage: RecordStage::Solved,
                    why: None,
                    branch: None,
                    commit: None,
                },
            },
        ),
        recording(5, id, pr_record(record, "Fix", RecordStage::Merged)),
        recording(
            6,
            id,
            crate::event::RecordAdd {
                gone: true,
                ..pr_record(record, "Fix", RecordStage::Merged)
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told)[1..],
        [
            &Chapter::Recorded {
                kind: RecordKind::Pr,
                title: "Fix".into(),
                stage: RecordStage::Open,
                url: None,
                why: None,
                branch: None,
                commit: None,
            },
            &Chapter::Restaged {
                kind: RecordKind::Pr,
                title: "Fix".into(),
                stage: RecordStage::Failed,
                changes: vec![super::RecordChange::Stage {
                    from: RecordStage::Open,
                    to: RecordStage::Failed,
                }],
            },
            &Chapter::Restaged {
                kind: RecordKind::Pr,
                title: "Fix".into(),
                stage: RecordStage::Merged,
                changes: vec![super::RecordChange::Stage {
                    from: RecordStage::Failed,
                    to: RecordStage::Merged,
                }],
            },
            &Chapter::Unrecorded {
                kind: RecordKind::Pr,
                title: "Fix".into()
            },
        ]
    );
}

#[test]
fn a_mark_is_told_by_the_words_of_its_target_only_when_it_changes() {
    let (id, step, record) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let mark = |seconds: i64, target: Ulid, on: bool| {
        event(
            seconds,
            Op::TaskMark {
                id,
                d: crate::event::Mark::new(target, on),
            },
        )
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        recording(2, id, pr_record(record, "Fix", RecordStage::Open)),
        mark(3, step, true),
        mark(4, step, true),
        mark(5, record, true),
        mark(6, step, false),
        mark(7, step, false),
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told)[3..],
        [
            &Chapter::Marked {
                text: "write it".into(),
                on: true
            },
            &Chapter::Marked {
                text: "Fix".into(),
                on: true
            },
            &Chapter::Marked {
                text: "write it".into(),
                on: false
            },
        ]
    );
}

#[test]
fn what_an_assistant_was_refused_is_no_layered_chapter() {
    let (id, done, open) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let record = Ulid::generate();
    let log = vec![
        agent_joined(),
        born(id, "ship it"),
        step_added(1, id, open, "test it"),
        event(5, Op::TaskDone { id, filled: false }),
        as_agent(step_dropped(6, id, open, "closed to it")),
        as_agent(recording(
            7,
            id,
            pr_record(record, "Fix", RecordStage::Open),
        )),
        as_agent(event(
            8,
            Op::TaskMark {
                id,
                d: crate::event::Mark::new(open, true),
            },
        )),
    ];
    let told = story(&log, id);
    assert_eq!(told.pages.len(), 3, "{:?}", chapters(&told));

    let own = vec![
        agent_joined(),
        as_agent(born(id, "ship it")),
        as_agent(step_added(1, id, done, "write it")),
        as_agent(event(
            3,
            Op::StepDone {
                id,
                d: StepRef { step: done },
            },
        )),
        as_agent(step_dropped(4, id, done, "too late")),
    ];
    let told = story(&own, id);
    assert_eq!(told.pages.len(), 3, "{:?}", chapters(&told));
}

#[test]
fn what_an_assistant_may_do_on_its_own_task_is_told() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        agent_joined(),
        as_agent(born(id, "ship it")),
        as_agent(step_added(1, id, step, "write it")),
        as_agent(step_dropped(2, id, step, "folded in")),
    ];

    let told = story(&log, id);

    assert!(matches!(chapters(&told)[2], Chapter::StepDropped { .. }));
}

#[test]
fn an_assistant_taking_a_record_out_is_no_chapter_and_the_persons_is() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let gone = crate::event::RecordAdd {
        gone: true,
        ..pr_record(record, "Fix", RecordStage::Open)
    };
    let mut log = vec![
        agent_joined(),
        as_agent(born(id, "ship it")),
        as_agent(recording(
            2,
            id,
            pr_record(record, "Fix", RecordStage::Open),
        )),
        as_agent(recording(3, id, gone.clone())),
    ];
    let told = story(&log, id);
    assert!(
        chapters(&told)
            .iter()
            .all(|one| !matches!(one, Chapter::Unrecorded { .. })),
        "{:?}",
        chapters(&told)
    );

    log.push(recording(4, id, gone));
    assert!(matches!(
        chapters(&story(&log, id)).last(),
        Some(Chapter::Unrecorded { .. })
    ));
}

#[test]
fn a_mark_on_something_the_task_does_not_have_is_no_chapter() {
    let id = Ulid::generate();
    let log = vec![
        born(id, "ship it"),
        event(
            1,
            Op::TaskMark {
                id,
                d: crate::event::Mark::new(Ulid::generate(), true),
            },
        ),
    ];

    assert_eq!(story(&log, id).pages.len(), 1);
}

#[test]
fn a_restage_is_told_with_the_branch_and_commit_it_said() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        recording(1, id, pr_record(record, "Fix", RecordStage::Open)),
        event(
            2,
            Op::RecordStage {
                id,
                d: crate::event::Restage {
                    record,
                    stage: RecordStage::Merged,
                    why: None,
                    branch: Some("fix/it".into()),
                    commit: Some("abc123".into()),
                },
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told)[2..],
        [&Chapter::Restaged {
            kind: RecordKind::Pr,
            title: "Fix".into(),
            stage: RecordStage::Merged,
            changes: vec![
                super::RecordChange::Stage {
                    from: RecordStage::Open,
                    to: RecordStage::Merged,
                },
                super::RecordChange::Branch {
                    from: None,
                    to: Some("fix/it".into()),
                },
                super::RecordChange::Commit {
                    from: None,
                    to: Some("abc123".into()),
                },
            ],
        }]
    );
}
