use super::*;
use std::collections::BTreeMap;
use tisty_plugin::trust::Provenance;

fn plugin(id: &str) -> Installed {
    Installed {
        id: id.to_owned(),
        name: format!("The {id}"),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
        sealed_by: None,
        stated: tisty_plugin::runs::Stated::default(),
    }
}

#[test]
fn each_run_is_told_with_its_plugin_and_script_under_a_name_of_its_own() {
    let runs = Runs::default();
    let one = runs.begin(&plugin("alpha"), "a.sh", &|_| ());
    let _two = runs.begin(&plugin("alpha"), "a.sh", &|_| ());

    let now = runs.now();
    assert_eq!(now.len(), 2);
    assert_ne!(now[0].run, now[1].run);
    assert_eq!(
        now[0],
        Going {
            run: one.run.clone(),
            plugin: "alpha".to_owned(),
            name: "The alpha".to_owned(),
            script: "a.sh".to_owned(),
        }
    );
}

#[test]
fn stopping_one_leaves_the_others_running() {
    let runs = Runs::default();
    let one = runs.begin(&plugin("alpha"), "a.sh", &|_| ());
    let two = runs.begin(&plugin("beta"), "b.sh", &|_| ());

    runs.stop(&two.run);

    assert!(!one.stopped());
    assert!(two.stopped());
}

#[test]
fn only_the_name_of_a_run_stops_it_never_its_plugin_or_script() {
    let runs = Runs::default();
    let one = runs.begin(&plugin("alpha"), "a.sh", &|_| ());

    for word in [
        "",
        "alpha",
        "The alpha",
        "a.sh",
        "01ARZ3NDEKTSV4RRFFQ69G5FAV",
    ] {
        runs.stop(word);
    }

    assert!(!one.stopped());
}

#[test]
fn a_stop_is_told_only_once_the_run_ends() {
    let told = Mutex::new(Vec::new());
    let tell = |going: Vec<Going>| told.lock().unwrap().push(going.len());
    let runs = Runs::default();
    let one = runs.begin(&plugin("alpha"), "a.sh", &tell);

    runs.stop(&one.run);
    assert_eq!(*told.lock().unwrap(), [1]);
    assert_eq!(runs.now().len(), 1);

    drop(one);
    assert_eq!(*told.lock().unwrap(), [1, 0]);
    assert!(runs.now().is_empty());
}

#[test]
fn the_last_list_told_is_always_the_one_that_stands() {
    let told = Mutex::new(Vec::new());
    let tell = |going: Vec<Going>| told.lock().unwrap().push(going.len());
    let runs = Runs::default();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..50 {
                    drop(runs.begin(&plugin("alpha"), "a.sh", &tell));
                }
            });
        }
    });

    let told = told.into_inner().unwrap();
    assert_eq!(told.len(), 800);
    assert_eq!(told.last(), Some(&0));
    for pair in told.windows(2) {
        assert_eq!(pair[0].abs_diff(pair[1]), 1);
    }
}
