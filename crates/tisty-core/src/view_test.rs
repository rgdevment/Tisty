use super::*;
use crate::model::{DateSpec, Status, Task};
use ulid::Ulid;

fn today() -> Date {
    "2026-08-05".parse().unwrap()
}

fn task(title: &str) -> Task {
    Task::new(Ulid::generate(), title, "a0")
}

fn dated(title: &str, day: &str) -> Task {
    let mut t = task(title);
    t.date = Some(DateSpec::all_day(day.parse().unwrap(), "UTC"));
    t
}

fn due(title: &str, day: &str) -> Task {
    let mut t = task(title);
    t.deadline = Some(DateSpec::all_day(day.parse().unwrap(), "UTC"));
    t
}

fn filter(f: impl FnOnce(&mut Filter)) -> Filter {
    let mut filter = Filter::default();
    f(&mut filter);
    filter
}

fn asked(task: &Task, query: &str) -> Option<Hit> {
    matches_query(task, &crate::text::terms(query))
}

#[test]
fn a_word_is_found_whether_or_not_the_accent_was_typed() {
    let mut task = task("Llamar al médico");
    task.description = Some("y pedir la analítica".into());

    assert!(asked(&task, "medico").is_some(), "sin tilde no aparece");
    assert!(asked(&task, "médico").is_some());
    assert!(asked(&task, "MEDICO").is_some());
    assert!(asked(&task, "analitica").is_some());
    assert!(asked(&task, "nada de eso").is_none());
}

#[test]
fn the_words_do_not_have_to_be_written_together_or_in_order() {
    let mut task = task("Llamar al médico por la analítica");
    task.description = Some("del control anual".into());

    assert!(asked(&task, "analitica llamar").is_some());
    assert!(asked(&task, "medico anual").is_some(), "titulo y cuerpo");
    assert!(asked(&task, "medico dentista").is_none(), "todas o nada");
}

#[test]
fn a_phrase_in_quotes_keeps_its_order() {
    let task = task("Llamar al médico por la analítica");

    assert!(asked(&task, "\"al médico\"").is_some());
    assert!(asked(&task, "\"médico al\"").is_none());
}

#[test]
fn what_the_title_holds_outranks_what_the_journal_mentions() {
    let mut named = task("presupuesto del condominio");
    named.description = Some("nada".into());
    let mut aside = task("llamar a la administradora");
    aside.description = Some("preguntar por el presupuesto".into());

    assert_eq!(asked(&named, "presupuesto"), Some(Hit::Named));
    assert_eq!(asked(&aside, "presupuesto"), Some(Hit::Mentioned));
}

#[test]
fn repeating_keeps_only_what_comes_back() {
    let f = filter(|f| f.repeating = true);
    let mut habit = dated("regar", "2026-08-20");
    habit.repeat = Some(crate::model::Repeat::due(crate::model::Cadence {
        every: 1,
        unit: crate::model::Unit::Week,
    }));

    assert!(f.matches(&habit, today()));
    assert!(!f.matches(&dated("una vez", "2026-08-20"), today()));
    assert!(!f.matches(&task("sin fecha"), today()));
}

#[test]
fn repeating_says_nothing_about_the_day() {
    let f = filter(|f| f.repeating = true);
    let mut far = dated("anual", "2027-01-01");
    far.repeat = Some(crate::model::Repeat::due(crate::model::Cadence {
        every: 1,
        unit: crate::model::Unit::Year,
    }));

    assert!(f.matches(&far, today()));
}

#[test]
fn undated_is_everything_waiting_for_no_day() {
    let f = filter(|f| f.window = Some(Window::Undated));

    assert!(f.matches(&task("no date"), today()));
    assert!(!f.matches(&dated("today", "2026-08-05"), today()));
    assert!(!f.matches(&dated("overdue", "2026-08-01"), today()));
}

#[test]
fn today_keeps_undated_work_in_sight() {
    let f = filter(|f| f.window = Some(Window::Today));

    assert!(f.matches(&task("no date"), today()));
    assert!(f.matches(&dated("overdue", "2026-08-01"), today()));
    assert!(f.matches(&dated("today", "2026-08-05"), today()));
    assert!(!f.matches(&dated("later", "2026-08-09"), today()));
}

#[test]
fn a_day_means_that_day_and_not_everything_before_it() {
    let f = filter(|f| f.window = Some(Window::On("2026-08-06".parse().unwrap())));

    assert!(f.matches(&dated("tomorrow", "2026-08-06"), today()));
    assert!(!f.matches(&dated("today", "2026-08-05"), today()));
    assert!(!f.matches(&task("no date"), today()));
}

#[test]
fn a_week_reaches_forward_but_still_shows_what_is_late() {
    let f = filter(|f| f.window = Some(Window::Until("2026-08-12".parse().unwrap())));

    assert!(f.matches(&dated("late", "2026-07-30"), today()));
    assert!(f.matches(&dated("within", "2026-08-11"), today()));
    assert!(!f.matches(&dated("beyond", "2026-08-20"), today()));
    assert!(
        !f.matches(&task("no date"), today()),
        "undated is not a week"
    );
}

#[test]
fn what_is_ahead_never_repeats_what_today_already_showed() {
    let f = filter(|f| f.window = Some(Window::After(today())));

    assert!(f.matches(&dated("later", "2026-08-09"), today()));
    assert!(!f.matches(&dated("today", "2026-08-05"), today()));
    assert!(!f.matches(&dated("overdue", "2026-08-01"), today()));
    assert!(
        !f.matches(&task("no date"), today()),
        "undated work is not ahead: today already claims it"
    );
}

#[test]
fn a_day_that_passed_is_late_and_only_a_deadline_makes_it_overdue() {
    let overdue = filter(|f| f.window = Some(Window::Stands(Standing::Overdue)));
    let late = filter(|f| f.window = Some(Window::Stands(Standing::Late)));

    assert!(!overdue.matches(&dated("meant for yesterday", "2026-08-04"), today()));
    assert!(late.matches(&dated("meant for yesterday", "2026-08-04"), today()));
    assert!(!late.matches(&dated("today", "2026-08-05"), today()));
    assert!(!late.matches(&task("no date"), today()));
}

#[test]
fn a_close_deadline_claims_today_even_when_the_work_starts_later() {
    let today_window = filter(|f| f.window = Some(Window::Today));
    let mut starts_later = due("hand it in", "2026-08-07");
    starts_later.date = Some(DateSpec::all_day("2026-08-07".parse().unwrap(), "UTC"));
    let mut far = due("far off", "2026-09-30");
    far.date = Some(DateSpec::all_day("2026-08-20".parse().unwrap(), "UTC"));

    assert!(today_window.matches(&starts_later, today()));
    assert!(!today_window.matches(&far, today()));
}

#[test]
fn what_today_claims_by_its_deadline_is_not_ahead_as_well() {
    let ahead = filter(|f| f.window = Some(Window::After(today())));
    let mut starts_later = due("hand it in", "2026-08-07");
    starts_later.date = Some(DateSpec::all_day("2026-08-07".parse().unwrap(), "UTC"));
    let mut far = due("far off", "2026-09-30");
    far.date = Some(DateSpec::all_day("2026-08-20".parse().unwrap(), "UTC"));

    assert!(!ahead.matches(&starts_later, today()));
    assert!(ahead.matches(&far, today()));
}

#[test]
fn a_task_started_before_its_deadline_is_underway() {
    let underway = filter(|f| f.window = Some(Window::Stands(Standing::Underway)));
    let mut started = due("migration", "2026-09-30");
    started.date = Some(DateSpec::all_day("2026-07-06".parse().unwrap(), "UTC"));

    assert!(underway.matches(&started, today()));
    assert!(!underway.matches(&due("not started", "2026-09-30"), today()));
    assert!(!underway.matches(&dated("meant for yesterday", "2026-08-04"), today()));
}

#[test]
fn a_deadline_that_passed_is_overdue_whatever_day_you_meant_to_do_it() {
    let f = filter(|f| f.window = Some(Window::Stands(Standing::Overdue)));

    assert!(
        f.matches(&due("the paperwork", "2026-08-04"), today()),
        "a limit that ran out yesterday is the whole point of having one"
    );
    assert!(!f.matches(&due("still has time", "2026-08-06"), today()));

    let mut planned_later = due("filed late on purpose", "2026-08-04");
    planned_later.date = Some(DateSpec::all_day("2026-08-09".parse().unwrap(), "UTC"));
    assert!(
        f.matches(&planned_later, today()),
        "meaning to get to it next week does not un-expire the limit"
    );
}

#[test]
fn tags_narrow_and_do_not_widen() {
    let mut t = task("both");
    t.tags = vec![Tag::new("backend").unwrap(), Tag::new("urgent").unwrap()];
    let mut one = task("one");
    one.tags = vec![Tag::new("backend").unwrap()];

    let f = filter(|f| {
        f.tags = vec![Tag::new("backend").unwrap(), Tag::new("urgent").unwrap()];
    });

    assert!(f.matches(&t, today()));
    assert!(!f.matches(&one, today()));
}

#[test]
fn several_lists_mean_any_of_them() {
    let (a, b) = (Ulid::generate(), Ulid::generate());
    let mut first = task("in a");
    first.list = Some(a);
    let mut other = task("in neither");
    other.list = Some(Ulid::generate());

    let f = filter(|f| f.lists = vec![a, b]);

    assert!(f.matches(&first, today()));
    assert!(!f.matches(&other, today()));
    assert!(!f.matches(&task("loose"), today()));
}

#[test]
fn a_whole_keeps_itself_and_its_parts_and_nothing_else() {
    let whole = task("project");
    let mut part = task("a part");
    part.part_of = Some(whole.id);
    let mut other_part = task("part of another");
    other_part.part_of = Some(Ulid::generate());

    let f = filter(|f| f.wholes = vec![whole.id]);

    assert!(f.matches(&whole, today()));
    assert!(f.matches(&part, today()));
    assert!(!f.matches(&other_part, today()));
    assert!(!f.matches(&task("loose"), today()));
}

#[test]
fn several_wholes_mean_any_of_them() {
    let (a, b) = (task("a"), task("b"));
    let mut in_b = task("in b");
    in_b.part_of = Some(b.id);

    let f = filter(|f| f.wholes = vec![a.id, b.id]);

    assert!(f.matches(&a, today()));
    assert!(f.matches(&in_b, today()));
    assert!(!f.matches(&task("loose"), today()));
}

#[test]
fn a_whole_narrows_beside_the_window_and_the_scope() {
    let whole = task("project");
    let mut late = dated("part, later", "2026-08-20");
    late.part_of = Some(whole.id);
    let mut now = dated("part, today", "2026-08-05");
    now.part_of = Some(whole.id);
    let mut closed = task("part, done");
    closed.part_of = Some(whole.id);
    closed.status = Status::Done;

    let f = filter(|f| {
        f.wholes = vec![whole.id];
        f.window = Some(Window::Today);
    });
    assert!(f.matches(&now, today()));
    assert!(!f.matches(&late, today()));
    assert!(!f.matches(&closed, today()));

    let archive = filter(|f| {
        f.wholes = vec![whole.id];
        f.scope = Scope::Archived;
    });
    assert!(archive.matches(&closed, today()));
    assert!(!archive.matches(&now, today()));
}

#[test]
fn no_wholes_asked_keeps_every_task() {
    let mut part = task("a part");
    part.part_of = Some(Ulid::generate());

    let f = filter(|_| {});

    assert!(f.wholes.is_empty());
    assert!(f.matches(&part, today()));
    assert!(f.matches(&task("loose"), today()));
}

#[test]
fn the_archive_and_the_open_work_never_mix() {
    let mut done = task("finished");
    done.status = Status::Done;

    let open = filter(|_| {});
    let archive = filter(|f| f.scope = Scope::Archived);

    assert!(open.matches(&task("open"), today()));
    assert!(!open.matches(&done, today()));
    assert!(archive.matches(&done, today()));
    assert!(!archive.matches(&task("open"), today()));
}

#[test]
fn the_inbox_is_what_no_list_claimed() {
    let mut filed = task("filed");
    filed.list = Some(Ulid::generate());

    let f = filter(|f| f.inbox = true);

    assert!(f.matches(&task("loose"), today()));
    assert!(!f.matches(&filed, today()));
}

#[test]
fn a_layer_filter_keeps_only_what_reads_that_way() {
    let mut errand = task("buy bread");
    errand.status = Status::Done;
    errand.retally();

    let mut told = task("renew the certificate");
    told.status = Status::Done;
    told.description = Some(
        "the authority took nine days to issue it, and the renewal has to be started again \
         from the beginning because the old one was tied to a domain nobody uses any more, \
         so the address on file is wrong as well"
            .into(),
    );
    told.steps = (0..4)
        .map(|n| crate::model::Step {
            dropped: None,
            paged: false,
            id: Ulid::generate(),
            text: format!("step {n}"),
            done: true,
            order: format!("a{n}"),
            by_agent: false,
            said: false,
        })
        .collect();
    told.retally();

    let mut turn = task("water the plants");
    turn.status = Status::Done;
    turn.after = Some(Ulid::generate());
    turn.retally();

    let stories = filter(|f| {
        f.scope = Scope::Archived;
        f.reading = Some(Reading::Story);
    });
    let traces = filter(|f| {
        f.scope = Scope::Archived;
        f.reading = Some(Reading::Trace);
    });

    assert!(stories.matches(&told, today()));
    assert!(!stories.matches(&errand, today()));
    assert!(!stories.matches(&turn, today()));
    assert!(traces.matches(&errand, today()));
}

fn journalled(title: &str, bodies: &[&str]) -> Task {
    let mut t = task(title);
    t.log = bodies
        .iter()
        .map(|body| crate::model::LogEntry {
            step: None,
            id: Ulid::generate(),
            at: jiff::Timestamp::UNIX_EPOCH,
            tz: None,
            body: body.to_string(),
            by: None,
            via: None,
            replaces: None,
        })
        .collect();
    t
}

#[test]
fn a_body_match_says_the_newest_journal_line_that_holds_it() {
    let t = journalled(
        "migrate the reader",
        &[
            "first try\nwe chose postgres",
            "on second thought\nwe chose sqlite",
        ],
    );

    assert_eq!(
        mentioned_where(&t, "chose"),
        Some(("journal", "we chose sqlite".to_string()))
    );
}

#[test]
fn a_name_match_needs_no_line() {
    let t = journalled("chose a database", &["we chose sqlite"]);

    assert_eq!(mentioned_where(&t, "chose"), None);
}

#[test]
fn a_long_line_is_clipped_on_a_character_not_a_byte() {
    let long = format!("decisión {}", "ñ".repeat(400));

    let line = clipped(&long);

    assert_eq!(line.chars().count(), 201);
    assert!(line.ends_with('…'));
}

#[test]
fn a_long_line_comes_whole_so_its_reader_cuts_it_where_the_word_is() {
    let long = format!("{} decisión", "ñ".repeat(400));
    let t = journalled("migrate", &[&long]);

    let (_, line) = mentioned_where(&t, "decision").unwrap();

    assert_eq!(line, long);
}

#[test]
fn the_words_a_title_or_a_tag_says_are_not_the_ones_left_to_look_for() {
    let mut t = journalled("migrate the reader", &["we chose postgres"]);
    t.tags = vec![crate::model::Tag::new("agent").unwrap()];
    let asked = crate::text::terms("reader agent postgres");

    assert_eq!(unnamed(&t, &asked), vec!["postgres".to_string()]);
}

#[test]
fn with_several_words_the_line_is_the_one_the_name_does_not_already_say() {
    let t = journalled(
        "migrate the reader",
        &["looked at the reader", "we chose postgres"],
    );

    assert_eq!(
        mentioned_where(&t, "reader postgres"),
        Some(("journal", "we chose postgres".to_string()))
    );
}

#[test]
fn the_newest_entry_is_the_one_written_last_not_the_one_listed_last() {
    let mut t = journalled("migrate", &["we chose sqlite", "we chose postgres"]);
    t.log[0].at = jiff::Timestamp::from_second(200).unwrap();
    t.log[1].at = jiff::Timestamp::from_second(100).unwrap();

    assert_eq!(
        mentioned_where(&t, "chose"),
        Some(("journal", "we chose sqlite".to_string()))
    );
}

#[test]
fn a_word_a_tag_already_says_is_not_the_line_looked_for() {
    let mut t = journalled("migrate", &["we chose sqlite", "the agent looked"]);
    t.tags = vec![crate::model::Tag::new("agent").unwrap()];

    assert_eq!(
        mentioned_where(&t, "agent sqlite"),
        Some(("journal", "we chose sqlite".to_string()))
    );
}

#[test]
fn a_task_holds_each_word_its_name_or_its_words_say() {
    let mut one = task("Restart the watcher");
    one.description = Some("After the laptop wakes.".into());
    let terms: Vec<String> = ["watcher", "wakes", "hibernate"]
        .iter()
        .map(|one| (*one).to_string())
        .collect();

    assert_eq!(terms_held(&one, &terms), [&terms[0], &terms[1]]);
    assert!(terms_held(&one, &[]).is_empty());
    assert!(terms_held(&task("Nothing here"), &terms).is_empty());
}

fn spoken(title: &str, drop: bool) -> Task {
    let mut t = task(title);
    t.resolved = Some(crate::model::Resolved {
        at: jiff::Timestamp::from_second(1_800_000_000).unwrap(),
        by: crate::event::DeviceId("dev_agent".into()),
        entry: Ulid::generate(),
        via: None,
        drop,
        branch: None,
        pr: None,
    });
    t
}

#[test]
fn the_said_filter_keeps_open_tasks_an_agent_called_done_or_not_worth_doing() {
    let f = filter(|f| f.said = true);

    assert!(f.matches(&spoken("said done", false), today()));
    assert!(f.matches(&spoken("said not doing", true), today()));
    assert!(!f.matches(&task("nobody spoke"), today()));
}

#[test]
fn the_said_filter_drops_a_closed_task_that_still_carries_the_word() {
    let f = filter(|f| {
        f.said = true;
        f.scope = Scope::Either;
    });
    let mut done = spoken("closed", false);
    done.status = Status::Done;
    let mut dropped = spoken("also closed", true);
    dropped.status = Status::Dropped;

    assert!(!f.matches(&done, today()));
    assert!(!f.matches(&dropped, today()));
    assert!(f.matches(&spoken("still open", false), today()));
}

#[test]
fn the_said_filter_narrows_to_the_lists_asked() {
    let list = Ulid::generate();
    let mut here = spoken("here", false);
    here.list = Some(list);
    let mut there = spoken("there", false);
    there.list = Some(Ulid::generate());

    let f = filter(|f| {
        f.said = true;
        f.lists = vec![list];
    });

    assert!(f.matches(&here, today()));
    assert!(!f.matches(&there, today()));
}

#[test]
fn a_loose_task_reads_only_under_its_own_project() {
    let loose = task("loose");

    assert_eq!(projects(&loose).collect::<Vec<_>>(), vec![loose.id]);
}

#[test]
fn a_part_reads_under_its_whole_then_under_its_own_project() {
    let whole = task("whole");
    let mut part = task("part");
    part.part_of = Some(whole.id);

    assert_eq!(projects(&part).collect::<Vec<_>>(), vec![whole.id, part.id]);
}
