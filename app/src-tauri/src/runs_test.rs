use super::*;

fn was(version: &str, ended: bool) -> Runs {
    Runs {
        version: version.into(),
        started: 1,
        ended,
        ..Runs::default()
    }
}

#[test]
fn a_run_that_never_said_goodbye_is_told_once_the_next_one_begins() {
    let (runs, told) = next(Some(&was("1.56.0", false)), "1.56.0", 10);
    assert!(told.without_goodbye);
    assert_eq!(runs.started, 10);
    assert!(!runs.ended);
}

#[test]
fn a_run_that_said_goodbye_is_not_told() {
    let (_, told) = next(Some(&was("1.56.0", true)), "1.56.0", 10);
    assert_eq!(told, Told::default());
}

#[test]
fn an_update_ends_the_run_that_installs_it() {
    let (runs, told) = next(Some(&was("1.55.0", false)), "1.56.0", 10);
    assert!(!told.without_goodbye);
    assert_eq!(told.updated_from.as_deref(), Some("1.55.0"));
    assert_eq!(runs.updated, Some(10));
    assert_eq!(runs.updated_from.as_deref(), Some("1.55.0"));
}

#[test]
fn the_first_run_tells_nothing() {
    let (runs, told) = next(None, "1.56.0", 10);
    assert_eq!(told, Told::default());
    assert_eq!(runs.version, "1.56.0");
}
