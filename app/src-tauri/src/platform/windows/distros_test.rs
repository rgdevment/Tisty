use super::*;

#[test]
fn the_running_distros_are_some_of_the_known_ones_and_asking_never_hangs() {
    let known: Vec<String> = Current
        .registered()
        .into_iter()
        .map(|one| one.name)
        .collect();
    let started = std::time::Instant::now();

    let running = Current.running();

    println!("running: {running:?} of {known:?}");
    assert!(started.elapsed() < std::time::Duration::from_secs(8));
    assert!(running.iter().all(|one| known.contains(one)));
}
