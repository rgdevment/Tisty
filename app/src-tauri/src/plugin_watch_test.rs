use super::*;

fn after(start: Instant, seconds: u64) -> Instant {
    start + Duration::from_secs(seconds)
}

fn looked_each_second(watch: &mut Watch, start: Instant, seconds: std::ops::RangeInclusive<u64>) {
    for at in seconds {
        watch.look(after(start, at));
    }
}

#[test]
fn a_page_that_owes_an_answer_long_enough_holds_the_window_until_it_gives_one() {
    let start = Instant::now();
    let mut watch = Watch::new(start);
    watch.asked(start);

    looked_each_second(&mut watch, start, 1..=7);
    assert!(!watch.holds(after(start, 7)));
    looked_each_second(&mut watch, start, 8..=8);
    assert!(watch.holds(after(start, 8)));

    watch.answered();
    assert!(!watch.holds(after(start, 9)));
}

#[test]
fn a_second_question_does_not_give_the_page_more_time() {
    let start = Instant::now();
    let mut watch = Watch::new(start);
    watch.asked(start);
    looked_each_second(&mut watch, start, 1..=3);
    watch.asked(after(start, 3));
    looked_each_second(&mut watch, start, 4..=8);

    assert!(watch.holds(after(start, 8)));
}

#[test]
fn a_page_never_asked_holds_nothing() {
    let start = Instant::now();
    let mut watch = Watch::new(start);
    looked_each_second(&mut watch, start, 1..=60);

    assert!(!watch.holds(after(start, 60)));
}

#[test]
fn a_computer_that_slept_over_a_question_is_not_a_page_that_holds() {
    let start = Instant::now();
    let mut watch = Watch::new(start);
    watch.asked(start);
    watch.look(after(start, 1));
    watch.look(after(start, 3600));

    assert!(!watch.holds(after(start, 3600)));
    looked_each_second(&mut watch, start, 3601..=3608);
    assert!(watch.holds(after(start, 3608)));
}

#[test]
fn it_asks_at_once_and_then_only_now_and_then() {
    let start = Instant::now();
    let mut watch = Watch::new(start);
    let asked: Vec<u64> = (0..=7).filter(|at| watch.asks(after(start, *at))).collect();

    assert_eq!(asked, [0, 3, 6]);
}

#[test]
fn a_hold_is_laid_on_a_plugin_only_when_it_is_the_only_one() {
    assert_eq!(
        suspect(vec!["kanban-board".to_owned()]).as_deref(),
        Some("kanban-board")
    );
    assert_eq!(suspect(vec!["a".to_owned(), "b".to_owned()]), None);
}
