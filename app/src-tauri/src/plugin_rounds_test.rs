use std::time::{Duration, Instant};

use super::*;

const ONE: &str = "kanban-board";
const OTHER: &str = "weather-board";

#[test]
fn a_plugin_sets_out_at_most_one_round_a_minute() {
    let rounds = Rounds::default();
    let start = Instant::now();

    assert_eq!(rounds.take(ONE, start, 7), Ok(()));
    let almost = start + EVERY - Duration::from_millis(1);
    assert_eq!(rounds.take(ONE, almost, 7), Err("busy"));
    assert_eq!(rounds.take(OTHER, almost, 7), Ok(()));
    assert_eq!(rounds.take(ONE, start + EVERY, 7), Ok(()));
}

#[test]
fn a_plugin_sets_out_at_most_its_rounds_for_the_day_and_again_the_next() {
    let rounds = Rounds::default();
    let start = Instant::now();
    for one in 0..ROUNDS_A_DAY {
        assert_eq!(rounds.take(ONE, start + EVERY * one, 7), Ok(()));
    }

    let after = start + EVERY * ROUNDS_A_DAY;
    assert_eq!(rounds.take(ONE, after, 7), Err("full"));
    assert_eq!(rounds.take(OTHER, after, 7), Ok(()));
    assert_eq!(rounds.take(ONE, after, 8), Ok(()));
}

#[test]
fn one_that_never_left_is_not_counted_for_the_day_and_still_makes_the_next_wait() {
    let rounds = Rounds::default();
    let start = Instant::now();
    for one in 0..ROUNDS_A_DAY * 2 {
        assert_eq!(rounds.take(ONE, start + EVERY * one, 7), Ok(()));
        assert_eq!(rounds.take(ONE, start + EVERY * one, 7), Err("busy"));
        rounds.give_back(ONE, 7);
    }
    rounds.give_back(OTHER, 7);
    rounds.give_back(ONE, 7);
    for one in ROUNDS_A_DAY * 2..ROUNDS_A_DAY * 3 {
        assert_eq!(rounds.take(ONE, start + EVERY * one, 7), Ok(()));
    }
    assert_eq!(
        rounds.take(ONE, start + EVERY * ROUNDS_A_DAY * 3, 7),
        Err("full")
    );
}

#[test]
fn only_a_plugin_that_is_open_and_was_given_it_sets_one_out() {
    use tisty_plugin::manifest::Reach;
    use tisty_plugin::record::{Grant, Installed};
    use tisty_plugin::trust::Provenance;

    let approved = Approved::default();
    assert_eq!(may(&approved, ONE), Err("stopped"));
    let round = Grant {
        id: PERMISSION.to_owned(),
        required: false,
        reach: Reach::Everything,
        within: None,
    };
    let record = |granted: Vec<Grant>| Installed {
        id: ONE.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Listed,
        declared: vec![round.clone()],
        granted,
        guides: Default::default(),
        linked: Vec::new(),
        stated: Default::default(),
        sealed_by: None,
    };
    approved.open(record(vec![round.clone()]));
    assert_eq!(may(&approved, ONE), Ok(()));
    approved.renew(record(Vec::new()));
    assert_eq!(may(&approved, ONE), Err("stopped"));
}
