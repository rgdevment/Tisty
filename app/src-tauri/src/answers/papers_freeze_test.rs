use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const WRITES: usize = 400;
const DOCS_ENV: &str = "TISTY_FREEZE_DOCS";
const DATA_ENV: &str = "TISTY_FREEZE_DATA";
const TARGET_ENV: &str = "TISTY_FREEZE_TARGET";

fn ms(at: Duration) -> f64 {
    at.as_secs_f64() * 1000.0
}

fn percentile(sorted: &[Duration], of: f64) -> f64 {
    match sorted.len() {
        0 => 0.0,
        n => ms(sorted[(((n - 1) as f64) * of).round() as usize]),
    }
}

fn sorted(mut all: Vec<Duration>) -> Vec<Duration> {
    all.sort();
    all
}

fn a_five_millisecond_sleep_really_lasts() -> f64 {
    let total: Duration = (0..200)
        .map(|_| {
            let start = Instant::now();
            std::thread::sleep(Duration::from_millis(5));
            start.elapsed()
        })
        .sum();
    ms(total) / 200.0
}

#[test]
#[ignore]
fn an_agent_writing_400_times_in_a_row() {
    let (Ok(docs), Ok(data), Ok(target)) = (
        std::env::var(DOCS_ENV),
        std::env::var(DATA_ENV),
        std::env::var(TARGET_ENV),
    ) else {
        return;
    };
    let data = std::path::PathBuf::from(data);
    let docs = std::path::PathBuf::from(docs);
    let by = tisty_core::history::Writer::now(&data, Some("agent".into()));
    let start = Instant::now();
    for turn in 0..WRITES {
        let body = format!("# Agent\n\nwrite {turn}\n");
        tisty_core::docs::write_by(&docs, &by, &target, &body).unwrap();
    }
    println!("AGENT writes={WRITES} total_ms={:.1}", ms(start.elapsed()));
}

fn agent_in_another_process(session: &Session, target: &str) -> std::process::Child {
    let me = module_path!().split_once("::").unwrap().1;
    std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("{me}::an_agent_writing_400_times_in_a_row"),
            "--ignored",
            "--nocapture",
        ])
        .env(DOCS_ENV, session.paths.docs())
        .env(DATA_ENV, session.paths.data())
        .env(TARGET_ENV, target)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap()
}

#[test]
#[ignore]
fn the_window_stays_free_while_an_agent_writes_without_pause() {
    let (_tmp, mut session) = super::tests::session();
    let mine = super::tests::filed(&mut session, "# Mine\n\nstart\n");
    let theirs = super::tests::filed(&mut session, "# Theirs\n\nstart\n");
    let mut agent = agent_in_another_process(&session, &theirs);
    let session = Mutex::new(session);
    let over = AtomicBool::new(false);

    let (saves, probes) = std::thread::scope(|scope| {
        let saving = scope.spawn(|| {
            let mut body = "# Mine\n\nstart\n".to_string();
            let mut done: Vec<(Duration, Option<&'static str>, bool)> = Vec::new();
            let mut turn = 0;
            while !over.load(Ordering::SeqCst) {
                turn += 1;
                let since = tisty_core::docs::print_of_text(&body);
                let next = format!("# Mine\n\nedit {turn}\n");
                let start = Instant::now();
                let asked = saved(
                    &session,
                    mine.clone(),
                    next.clone(),
                    None,
                    Some(since),
                    None,
                );
                let took = start.elapsed();
                let overlapped = !over.load(Ordering::SeqCst);
                match asked {
                    Ok(_) => {
                        body = next;
                        done.push((took, None, overlapped));
                    }
                    Err(refused) => done.push((took, Some(refused.code), overlapped)),
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            done
        });
        let probing = scope.spawn(|| {
            let mut waits = Vec::new();
            while !over.load(Ordering::SeqCst) {
                let start = Instant::now();
                drop(held(&session));
                waits.push(start.elapsed());
                std::thread::sleep(Duration::from_millis(2));
            }
            waits
        });
        let output = {
            use std::io::Read;
            let mut out = String::new();
            agent
                .stdout
                .take()
                .unwrap()
                .read_to_string(&mut out)
                .unwrap();
            out
        };
        agent.wait().unwrap();
        over.store(true, Ordering::SeqCst);
        println!(
            "{}",
            output
                .lines()
                .find(|l| l.starts_with("AGENT"))
                .unwrap_or("AGENT missing")
        );
        (saving.join().unwrap(), probing.join().unwrap())
    });

    let overlapped = saves.iter().filter(|one| one.2).count();
    let ok = saves.iter().filter(|one| one.1.is_none()).count();
    let mut codes = std::collections::BTreeMap::new();
    for code in saves.iter().filter_map(|one| one.1) {
        *codes.entry(code).or_insert(0) += 1;
    }
    let times = sorted(saves.iter().map(|one| one.0).collect());
    println!(
        "SAVES n={} overlapping_the_agent={overlapped} ok={ok} refusals={codes:?} max_ms={:.1} p50_ms={:.1} p99_ms={:.1}",
        saves.len(),
        percentile(&times, 1.0),
        percentile(&times, 0.5),
        percentile(&times, 0.99),
    );
    let waits = sorted(probes);
    let over_ms = |limit: u64| {
        waits
            .iter()
            .filter(|one| **one > Duration::from_millis(limit))
            .count()
    };
    println!(
        "PROBE n={} max_ms={:.1} p99_ms={:.1} over_100ms={} over_1000ms={}",
        waits.len(),
        percentile(&waits, 1.0),
        percentile(&waits, 0.99),
        over_ms(100),
        over_ms(1000),
    );
    println!(
        "SLEEP 5ms really lasts {:.2} ms (mean of 200)",
        a_five_millisecond_sleep_really_lasts()
    );
    assert!(
        overlapped > 0,
        "the window never saved while the agent wrote"
    );
}
